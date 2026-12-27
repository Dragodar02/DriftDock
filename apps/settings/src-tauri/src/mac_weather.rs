//! Weather Sync uses the same coarse city, scheduler, HTTP client and WMO decoder as Windows.
use driftdock_ipc as ipc;
use muelle_config::{WeatherCity, WeatherLocationMode};
use muelle_weather::{Client, Condition, Coordinates, Demand, Refresh};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Default)]
struct State {
    city: Option<WeatherCity>,
    refresh: Refresh,
    last_tick: Option<u64>,
    failed: bool,
}
static STATE: LazyLock<Mutex<State>> = LazyLock::new(Default::default);

fn code(condition: Condition) -> u8 {
    match condition {
        Condition::Clear => ipc::WEATHER_CLEAR,
        Condition::PartlyCloudy | Condition::Overcast | Condition::Fog => ipc::WEATHER_CLOUDY,
        Condition::Drizzle | Condition::Rain | Condition::FreezingRain | Condition::Showers => {
            ipc::WEATHER_RAIN
        }
        Condition::Snow => ipc::WEATHER_SNOW,
        Condition::Thunderstorm => ipc::WEATHER_STORM,
        Condition::Unknown => ipc::WEATHER_NONE,
    }
}

fn location(city: &WeatherCity) -> Option<Coordinates> {
    if !city.valid() {
        return None;
    }
    Coordinates::new(
        f64::from(city.latitude_e2) / 100.,
        f64::from(city.longitude_e2) / 100.,
    )
    .ok()
}

pub fn configure(enabled: bool, city: Option<WeatherCity>) {
    if let Ok(mut state) = STATE.lock() {
        if state.city != city || !enabled {
            state.failed = false;
        }
        state
            .refresh
            .configure(enabled, city.as_ref().and_then(location));
        state.city = city;
    }
}

#[tauri::command]
pub fn set_weather_city(city: WeatherCity) -> Result<(), String> {
    if location(&city).is_none() {
        return Err("Invalid city".into());
    }
    let settings = super::SETTINGS.lock().map_err(|e| e.to_string())?;
    let cfg = muelle_config::update(&muelle_config::default_path(), |old| {
        let mut cfg = old.unwrap_or_default();
        cfg.weather_location_mode = WeatherLocationMode::City;
        cfg.weather_city = Some(city);
        Ok(cfg)
    })
    .map_err(|e| e.to_string())?;
    configure(settings.weather_sync, cfg.selected_weather_city().cloned());
    Ok(())
}

pub fn set_enabled(enabled: bool) {
    if let Ok(mut state) = STATE.lock() {
        let coordinates = state.city.as_ref().and_then(location);
        state.refresh.configure(enabled, coordinates);
        if !enabled {
            state.failed = false;
        }
    }
}

#[derive(serde::Serialize)]
pub struct Status {
    city: Option<WeatherCity>,
    celsius: Option<f32>,
    stale: bool,
    failed: bool,
}

#[tauri::command]
pub fn weather_status() -> Result<Status, String> {
    let state = STATE.lock().map_err(|e| e.to_string())?;
    let cached = state.refresh.cached(Instant::now());
    Ok(Status {
        city: state.city.clone(),
        celsius: cached.as_ref().map(|c| c.forecast.current.temperature_c),
        stale: cached.is_some_and(|c| c.stale),
        failed: state.failed,
    })
}

#[unsafe(no_mangle)]
extern "C" fn dd_temperature(degrees: &mut f32, condition: &mut u8, stale: &mut bool) -> bool {
    let Ok(state) = STATE.lock() else {
        return false;
    };
    let Some(cached) = state.refresh.cached(Instant::now()) else {
        return false;
    };
    *degrees = cached.forecast.current.temperature_c;
    *condition = code(cached.forecast.current.condition);
    *stale = cached.stale;
    true
}

pub fn current() -> Option<(u8, bool)> {
    let state = STATE.lock().ok()?;
    let obs = &state.refresh.cached(Instant::now())?.forecast.current;
    Some((code(obs.condition), obs.is_day == Some(false)))
}

// The existing AppKit visibility timer drives scheduling, even with multiple displays.
// The blocking client is constructed, used and dropped entirely on the worker.
#[unsafe(no_mangle)]
extern "C" fn dd_weather_tick(visible: bool) {
    if !visible {
        return;
    }
    let now = Instant::now();
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let ticket = {
        let Ok(mut state) = STATE.lock() else {
            return;
        };
        if state
            .last_tick
            .replace(unix)
            .is_some_and(|last| last.abs_diff(unix) > 60)
        {
            state.refresh.revalidate(now, unix as i64);
        }
        let Some(ticket) = state.refresh.begin(
            now,
            Demand {
                visible,
                online: true,
                energy_saver: false,
            },
        ) else {
            return;
        };
        ticket
    };
    let spawned = std::thread::Builder::new()
        .name("weather".into())
        .spawn(move || {
            let result = Client::new().and_then(|client| client.fetch(ticket.coordinates()));
            let failed = result.is_err();
            if let Ok(mut state) = STATE.lock()
                && state.refresh.finish(ticket, result, Instant::now())
            {
                state.failed = failed;
            }
        });
    if spawned.is_err()
        && let Ok(mut state) = STATE.lock()
    {
        let error = muelle_weather::Error::Unavailable {
            retry_after: Duration::from_secs(300),
        };
        if state.refresh.finish(ticket, Err(error), Instant::now()) {
            state.failed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forecast_mapping_and_city_validation() {
        assert_eq!(code(Condition::Snow), ipc::WEATHER_SNOW);
        assert_eq!(code(Condition::Thunderstorm), ipc::WEATHER_STORM);
        assert_eq!(code(Condition::Showers), ipc::WEATHER_RAIN);
        assert_eq!(code(Condition::Clear), ipc::WEATHER_CLEAR);
        let mut city = WeatherCity::from_degrees("Test".into(), 50.1234, -5.678).unwrap();
        assert_eq!(location(&city).unwrap().longitude(), -5.68);
        city.latitude_e2 = 9001;
        assert!(location(&city).is_none());
    }
}

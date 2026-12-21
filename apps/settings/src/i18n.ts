import type { Language } from "./config";
import en from "./i18n/en.json";
import uk from "./i18n/uk.json";
import pl from "./i18n/pl.json";
import ru from "./i18n/ru.json";
import de from "./i18n/de.json";
import es from "./i18n/es.json";
import fr from "./i18n/fr.json";
import zh from "./i18n/zh.json";
import hi from "./i18n/hi.json";
import ar from "./i18n/ar.json";
import bn from "./i18n/bn.json";
import pt from "./i18n/pt.json";
import ko from "./i18n/ko.json";
import fa from "./i18n/fa.json";
import tr from "./i18n/tr.json";

export type Texts = typeof en;
export type ResolvedLanguage = Exclude<Language, "auto">;
const TEXTS: Record<ResolvedLanguage, Texts> = {
  uk,
  pl,
  en,
  ru,
  de,
  es,
  fr,
  zh,
  hi,
  ar,
  bn,
  pt,
  ko,
  fa,
  tr,
};

/** Autonyms keep the language picker usable after an accidental selection. */
export const LANGUAGE_OPTIONS: readonly {
  value: ResolvedLanguage;
  label: string;
}[] = [
  { value: "uk", label: "Українська" },
  { value: "pl", label: "Polski" },
  { value: "en", label: "English" },
  { value: "ru", label: "Русский" },
  { value: "de", label: "Deutsch" },
  { value: "es", label: "Español" },
  { value: "fr", label: "Français" },
  { value: "zh", label: "简体中文" },
  { value: "hi", label: "हिन्दी" },
  { value: "ar", label: "العربية" },
  { value: "bn", label: "বাংলা" },
  { value: "pt", label: "Português" },
  { value: "ko", label: "한국어" },
  { value: "fa", label: "فارسی" },
  { value: "tr", label: "Türkçe" },
];

export function resolveLanguage(
  language: Language,
  systemLanguage: string,
): ResolvedLanguage {
  if (language !== "auto") return language;
  const primary = systemLanguage.toLowerCase().split(/[-_]/)[0];
  return Object.hasOwn(TEXTS, primary) ? primary as ResolvedLanguage : "en";
}

export function textsFor(language: ResolvedLanguage): Texts {
  return TEXTS[language];
}

export const characterText = {
  uk: {
    search: "Знайти персонажа", all: "Усі", daily: "Випадковий щодня", seasonalMix: "Зміна в межах сезону",
    apply: "Застосувати", preview: "Попередній перегляд", empty: "Збігів немає", mode: "Режим вибору", skillsCount:"скілів",
    title: "Персонаж", active: "Активний", count: "анімацій", santaCount: "21 анімація", skills: "Скіли цього персонажа",
    run: "Показати скіл зараз", period: "Інтервал, хв", bySeason: "За сезоном",
    rotate: "Усі по черзі", off: "Вимкнено", fixed: "Один персонаж", paused: "Ефекти призупинено",
    seasons: { winter: "Зима", autumn: "Осінь", summer: "Літо", spring: "Весна" },
    names: { santa: "Дід Мороз", fox: "Лисиця", cat: "Кіт", penguin: "Пінґо", hedgehog: "Колючка", bee: "Бзик", chameleon: "Хамі", ghost: "Буу", frog: "Жаба" },
    descriptions: {
      santa: "Будує сніговиків і літає на санях.",
      fox: "Риє нору й полює на листя.",
      cat: "Ловить пелюстки й ховається в коробці.",
      penguin: "Ковзає на пузі та ловить рибу.",
      hedgehog: "Ховає яблука і грає каштаном.",
      bee: "Шукає квіти й кружляє біля курсора.",
      chameleon: "Маскується й катається на хвилях.",
      ghost: "Крутить ліхтар і читає заклинання.",
      frog: "Стрибає по калюжах і співає під музику.",
    },
  },
  en: {
    search: "Search characters", all: "All", daily: "Random daily", seasonalMix: "Seasonal rotation",
    apply: "Apply", preview: "Preview", empty: "No matches", mode: "Selection mode", skillsCount:"skills",
    title: "Character", active: "Active", count: "animations", santaCount: "21 animations", skills: "Skills for this character",
    run: "Play skill now", period: "Interval, min", bySeason: "By season",
    rotate: "Take turns", off: "Off", fixed: "Fixed character", paused: "Effects are paused",
    seasons: { winter: "Winter", autumn: "Autumn", summer: "Summer", spring: "Spring" },
    names: { santa: "Santa", fox: "Ginger Fox", cat: "Sakura Cat", penguin: "Pingo", hedgehog: "Bristle", bee: "Buzz", chameleon: "Chami", ghost: "Boo", frog: "Umbrella Frog" },
    descriptions: {
      santa: "Builds snowmen and rides a sleigh.",
      fox: "Digs a burrow and hunts for leaves.",
      cat: "Catches petals and hides in a box.",
      penguin: "Slides on his belly and catches fish.",
      hedgehog: "Stores apples and plays chestnut football.",
      bee: "Finds flowers and follows the pointer.",
      chameleon: "Blends into the scenery and surfs.",
      ghost: "Spins a lantern and reads spells.",
      frog: "Splashes in puddles and sings along.",
    },
  },
};

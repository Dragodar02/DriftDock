#import <AppKit/AppKit.h>
#import <AVFoundation/AVFoundation.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <stdbool.h>

extern void dd_settings(void);
extern bool dd_temperature(float *,uint8_t *,bool *);
static NSString *const DDStripKey=@"DriftDock.ShowWidgets";
static NSNotificationName const DDSearchRequested=@"DriftDock.SearchRequested";

// One user-selected queue for all displays. No global media keys, Apple Events
// or changes to system volume. Nothing is opened or played at startup.
@interface DDMedia : NSObject<AVAudioPlayerDelegate>
@property(strong) AVAudioPlayer *player;
@property(copy) NSArray<NSURL *> *tracks;
@property NSInteger index;
+ (instancetype)shared;
@end

@implementation DDMedia
+ (instancetype)shared {
    static DDMedia *media;
    static dispatch_once_t once;
    dispatch_once(&once,^{ media=[DDMedia new]; });
    return media;
}
- (void)playIndex:(NSInteger)index {
    NSInteger count=_tracks.count;
    if (!count) return;
    _index=(index+count)%count;
    [_player stop];
    NSError *error=nil;
    _player=[[AVAudioPlayer alloc] initWithContentsOfURL:_tracks[_index] error:&error];
    _player.delegate=self;
    if (![_player play]) {
        _player=nil;
        if (error) [[NSAlert alertWithError:error] runModal];
        else NSBeep();
    }
}
- (void)open:(id)sender {
    NSOpenPanel *picker=NSOpenPanel.openPanel;
    picker.canChooseDirectories=NO;
    picker.allowsMultipleSelection=YES;
    picker.allowedContentTypes=@[UTTypeAudio];
    picker.prompt=@"Play";
    [NSApp activateIgnoringOtherApps:YES];
    if ([picker runModal]!=NSModalResponseOK || !picker.URLs.count) return;
    _tracks=picker.URLs;
    [self playIndex:0];
}
- (void)previous:(id)sender { [self playIndex:_index-1]; }
- (void)next:(id)sender { [self playIndex:_index+1]; }
- (void)toggle:(id)sender {
    if (!_player) [self open:sender];
    else if (_player.playing) [_player pause];
    else {
        if (_player.currentTime>=_player.duration-.05) _player.currentTime=0;
        [_player play];
    }
}
- (void)audioPlayerDidFinishPlaying:(AVAudioPlayer *)player successfully:(BOOL)ok {
    if (player!=_player) return;
    if (ok && _index+1<(NSInteger)_tracks.count) [self next:nil];
    else _player.currentTime=0;
}
@end

@interface DDWidgets : NSObject
@property(strong) NSPanel *strip;
@property(strong) NSButton *weather,*clock,*track,*play,*prev,*next;
@property(strong) NSDateFormatter *formatter;
@end

@implementation DDWidgets
- (NSButton *)button:(CGFloat)x width:(CGFloat)width label:(NSString *)label
               symbol:(NSString *)symbol owner:(id)owner action:(SEL)action {
    NSButton *b=[NSButton buttonWithTitle:symbol?@"":label target:owner action:action];
    if (symbol) b.image=[NSImage imageWithSystemSymbolName:symbol accessibilityDescription:label];
    b.bordered=NO;
    b.font=[NSFont systemFontOfSize:12 weight:NSFontWeightMedium];
    b.frame=NSMakeRect(x,3,width,28);
    b.toolTip=label;
    b.lineBreakMode=NSLineBreakByTruncatingTail;
    [b setAccessibilityLabel:label];
    [_strip.contentView addSubview:b];
    return b;
}
- (instancetype)initWithScreen:(NSScreen *)screen {
    if (!(self=[super init])) return nil;
    NSRect visible=screen.visibleFrame;
    CGFloat width=MIN(620.,NSWidth(visible)-32.);
    if (width<440.) return nil;
    NSRect rect=NSMakeRect(NSMidX(visible)-width/2,NSMaxY(visible)-40,width,34);
    _strip=panel(rect,NSFloatingWindowLevel+3,NO);
    NSVisualEffectView *glass=[[NSVisualEffectView alloc] initWithFrame:NSMakeRect(0,0,width,34)];
    glass.material=NSVisualEffectMaterialHUDWindow;
    glass.blendingMode=NSVisualEffectBlendingModeBehindWindow;
    glass.state=NSVisualEffectStateActive;
    glass.wantsLayer=YES;
    glass.layer.cornerRadius=14;
    glass.layer.masksToBounds=YES;
    _strip.contentView=glass;
    DDMedia *m=DDMedia.shared;
    [self button:7 width:28 label:@"Search" symbol:@"magnifyingglass" owner:self action:@selector(search:)];
    _weather=[self button:38 width:80 label:@"Weather Sync" symbol:nil owner:self action:@selector(settings:)];
    _track=[self button:121 width:width-349 label:@"Open audio…" symbol:nil owner:m action:@selector(open:)];
    _prev=[self button:width-225 width:28 label:@"Previous" symbol:@"backward.fill" owner:m action:@selector(previous:)];
    _play=[self button:width-196 width:28 label:@"Play" symbol:@"play.fill" owner:m action:@selector(toggle:)];
    _next=[self button:width-167 width:28 label:@"Next" symbol:@"forward.fill" owner:m action:@selector(next:)];
    _clock=[self button:width-136 width:130 label:@"Calendar" symbol:nil owner:self action:@selector(calendar:)];
    _formatter=[NSDateFormatter new];
    [_formatter setLocalizedDateFormatFromTemplate:@"EEEdMMMjm"];
    return self;
}
- (void)dealloc { [_strip orderOut:nil]; }
- (void)search:(id)sender {
    [NSNotificationCenter.defaultCenter postNotificationName:DDSearchRequested object:nil];
}
- (void)calendar:(id)sender {
    NSWorkspace *ws=NSWorkspace.sharedWorkspace;
    NSURL *url=[ws URLForApplicationWithBundleIdentifier:@"com.apple.iCal"];
    if (url) [ws openApplicationAtURL:url configuration:[NSWorkspaceOpenConfiguration configuration] completionHandler:nil];
}
- (void)settings:(id)sender { dd_settings(); }
- (void)refresh:(BOOL)hidden {
    if (hidden) { [_strip orderOut:nil]; return; }
    _clock.title=[_formatter stringFromDate:NSDate.date];
    [_clock setAccessibilityLabel:_clock.title];
    // The Rust receiver borrows initialized values, including a valid C bool.
    float temperature=0;
    uint8_t condition=0;
    bool stale=false;
    if (dd_temperature(&temperature,&condition,&stale)) {
        NSArray *icons=@[@"",@"☀",@"☁",@"☂",@"❄",@"ϟ"];
        NSString *symbol=condition<icons.count ? icons[condition] : @"";
        _weather.title=[NSString stringWithFormat:@"%@ %.0f°C%@",symbol,temperature,stale?@" *":@""];
        _weather.toolTip=stale?@"Cached weather · Open-Meteo":@"Weather · Open-Meteo";
    } else {
        _weather.title=@"Weather…";
        _weather.toolTip=@"Configure Weather Sync";
    }
    [_weather setAccessibilityLabel:_weather.title];
    DDMedia *m=DDMedia.shared;
    _prev.enabled=_next.enabled=m.tracks.count>1;
    _track.title=m.player ? m.tracks[m.index].lastPathComponent.stringByDeletingPathExtension : @"Open audio…";
    _track.toolTip=m.player ? [NSString stringWithFormat:@"%@ · %d:%02d",_track.title,(int)m.player.currentTime/60,(int)m.player.currentTime%60] : _track.title;
    [_track setAccessibilityLabel:_track.title];
    NSString *action=m.player.playing?@"Pause":@"Play";
    _play.image=[NSImage imageWithSystemSymbolName:m.player.playing?@"pause.fill":@"play.fill" accessibilityDescription:action];
    [_play setAccessibilityLabel:action];
    _play.toolTip=action;
    if (!_strip.visible) [_strip orderFrontRegardless];
}
@end

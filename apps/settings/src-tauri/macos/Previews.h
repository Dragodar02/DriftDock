#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <AppKit/AppKit.h>

// An explicit menu action asks for a one-shot preview of just this application's
// visible windows. Never ask TCC for a grant. Do not retain images after dismissal.
@interface DDPreviews : NSObject<NSWindowDelegate>
@property(strong) NSPanel *panel;
@property(strong) NSTextField *hint;
@property(strong) NSRunningApplication *app;
@property NSUInteger generation;
@property BOOL showingImages;
+ (instancetype)shared;
@end

@implementation DDPreviews
+ (instancetype)shared {
    static DDPreviews *previews;
    static dispatch_once_t once;
    dispatch_once(&once,^{ previews=[DDPreviews new]; });
    return previews;
}
- (void)windowWillClose:(NSNotification *)note {
    if (note.object!=_panel) return;
    _generation++;
    _showingImages=NO;
    _app=nil;
    _hint=nil;
    _panel=nil;
}
- (void)windowDidResignKey:(NSNotification *)note {
    if (note.object==_panel && _panel.visible) [_panel close];
}
- (void)activate:(id)sender {
    NSRunningApplication *app=_app;
    [_panel close];
    [app activateWithOptions:NSApplicationActivateIgnoringOtherApps];
}
- (void)render:(NSArray<SCWindow *> *)windows generation:(NSUInteger)token API_AVAILABLE(macos(14.0)) {
    if (token!=_generation || !_panel) return;
    if (_app.terminated) { [_panel close]; return; }
    if (!CGPreflightScreenCaptureAccess()) { _hint.stringValue=@"Window images unavailable."; return; }
    _showingImages=YES;
    NSUInteger count=0;
    for (SCWindow *window in windows) {
        if (window.owningApplication.processID!=_app.processIdentifier || !window.onScreen || window.windowLayer!=0 ||
            window.frame.size.width<50 || window.frame.size.height<40) continue;
        NSUInteger i=count++;
        NSButton *button=[NSButton buttonWithTitle:(window.title.length ? window.title : (_app.localizedName ?: @"Window"))
                                             target:self action:@selector(activate:)];
        button.frame=NSMakeRect(12+(i%2)*268,203-(i/2)*177,260,169);
        button.image=_app.icon;
        button.imagePosition=NSImageAbove;
        button.imageScaling=NSImageScaleProportionallyUpOrDown;
        button.lineBreakMode=NSLineBreakByTruncatingTail;
        button.toolTip=@"Activate application";
        [_panel.contentView addSubview:button];
        SCContentFilter *filter=[[SCContentFilter alloc] initWithDesktopIndependentWindow:window];
        SCStreamConfiguration *config=[SCStreamConfiguration new];
        CGFloat scale=MIN(480./window.frame.size.width,260./window.frame.size.height);
        config.width=MAX(2,round(window.frame.size.width*scale));
        config.height=MAX(2,round(window.frame.size.height*scale));
        config.showsCursor=NO;
        __weak NSButton *tile=button;
        [SCScreenshotManager captureImageWithFilter:filter configuration:config
            completionHandler:^(CGImageRef image,NSError *error) {
                if (!image || error) {
                    dispatch_async(dispatch_get_main_queue(), ^{
                        if (token==self.generation && !CGPreflightScreenCaptureAccess()) [self.panel close];
                    });
                    return;
                }
                CGImageRef copy=CGImageRetain(image);
                dispatch_async(dispatch_get_main_queue(), ^{
                    if (token==self.generation && !self.app.terminated && tile && CGPreflightScreenCaptureAccess())
                        tile.image=[[NSImage alloc] initWithCGImage:copy size:NSZeroSize];
                    CGImageRelease(copy);
                });
            }];
        if (count==4) break;
    }
    _hint.stringValue=count?@"Select an image to activate the app. Unavailable windows show the app icon.":@"No visible windows to preview.";
}
- (void)show:(NSRunningApplication *)app {
    [_panel close];
    if (!app || app.terminated) return;
    _app=app;
    NSUInteger token=++_generation;
    _panel=[[NSPanel alloc] initWithContentRect:NSMakeRect(0,0,552,418)
        styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable backing:NSBackingStoreBuffered defer:NO];
    _panel.title=app.localizedName ?: @"Windows";
    _panel.level=NSFloatingWindowLevel+4;
    _panel.releasedWhenClosed=NO;
    _panel.delegate=self;
    _panel.collectionBehavior=NSWindowCollectionBehaviorMoveToActiveSpace;
    _hint=[NSTextField labelWithString:@"Loading visible windows…"];
    _hint.frame=NSMakeRect(14,377,524,32);
    _hint.font=[NSFont systemFontOfSize:12];
    [_panel.contentView addSubview:_hint];
    NSButton *open=[NSButton buttonWithTitle:@"Activate application" target:self action:@selector(activate:)];
    open.frame=NSMakeRect(180,1,192,25);
    [_panel.contentView addSubview:open];
    [NSApp activateIgnoringOtherApps:YES];
    [_panel center];
    [_panel makeKeyAndOrderFront:nil];
    if (@available(macOS 14.0,*)) {
        if (!CGPreflightScreenCaptureAccess()) {
            _hint.stringValue=@"Preview unavailable. Screen Recording access has not been granted.";
            return;
        }
        [SCShareableContent getShareableContentExcludingDesktopWindows:YES onScreenWindowsOnly:YES
            completionHandler:^(SCShareableContent *content,NSError *error) {
                dispatch_async(dispatch_get_main_queue(), ^{
                    if (token!=self.generation) return;
                    if (error || !content) self.hint.stringValue=@"Window images unavailable.";
                    else [self render:content.windows generation:token];
                });
            }];
    } else _hint.stringValue=@"Window previews require macOS 14 or newer.";
}
@end

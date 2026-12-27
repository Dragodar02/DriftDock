// Compiled once per Apple architecture. All UI and scene ownership is on the main thread.
#import <AppKit/AppKit.h>
#import <MetalKit/MetalKit.h>
#import <QuartzCore/QuartzCore.h>
#import <ServiceManagement/ServiceManagement.h>
#include <stdbool.h>
#include <stddef.h>
#import "DockPins.h"
#import "Search.h"
#import "Wallpaper.h"

typedef struct {
    float w,h,start,end,top,dt,x,y;
    int32_t side;
    uint32_t clicked,hour,month;
    uint64_t now;
    float topInset;
    uint32_t music;
} DDInputs;
typedef struct { float rect[4], paint[4], params[4]; } DDQuad;
_Static_assert(sizeof(DDInputs)==64 && offsetof(DDInputs,music)==60 && sizeof(DDQuad)==48, "Rust scene ABI");
extern void dd_settings(void), dd_quit(void), dd_destroy(void *);
extern bool dd_enabled(bool);
extern void dd_weather_tick(bool);
extern const void *dd_shader(size_t *);
extern const void *dd_atlas(size_t, uint32_t *, uint32_t *);
extern void *dd_create(float,float,uint64_t);
extern const DDQuad *dd_frame(void *,const DDInputs *,size_t *);

@interface DDRenderer : NSObject
@property(strong) id<MTLDevice> device;
@property(strong) id<MTLCommandQueue> queue;
@property(strong) id<MTLRenderPipelineState> pipeline;
@property(copy) NSArray<id<MTLTexture>> *textures;
@end

@implementation DDRenderer
- (instancetype)init {
    if (!(self=[super init])) return nil;
    _device=MTLCreateSystemDefaultDevice();
    if (!_device) return nil;
    _queue=[_device newCommandQueue];
    size_t length=0;
    const void *bytes=dd_shader(&length);
    NSString *source=[[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding];
    NSError *error=nil;
    id<MTLLibrary> library=[_device newLibraryWithSource:source options:nil error:&error];
    if (!library) { NSLog(@"DriftDock Metal: %@",error); return nil; }
    MTLRenderPipelineDescriptor *pipeline=[MTLRenderPipelineDescriptor new];
    pipeline.vertexFunction=[library newFunctionWithName:@"seasonVertex"];
    pipeline.fragmentFunction=[library newFunctionWithName:@"seasonFragment"];
    MTLRenderPipelineColorAttachmentDescriptor *color=pipeline.colorAttachments[0];
    color.pixelFormat=MTLPixelFormatBGRA8Unorm;
    color.blendingEnabled=YES;
    color.sourceRGBBlendFactor=color.sourceAlphaBlendFactor=MTLBlendFactorOne;
    color.destinationRGBBlendFactor=color.destinationAlphaBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    _pipeline=[_device newRenderPipelineStateWithDescriptor:pipeline error:&error];
    if (!_pipeline || !_queue) { NSLog(@"DriftDock pipeline: %@",error); return nil; }
    NSMutableArray *textures=[NSMutableArray array];
    for (size_t i=0;;i++) {
        uint32_t w=0,h=0;
        const void *rgba=dd_atlas(i,&w,&h);
        if (!rgba) break;
        MTLTextureDescriptor *desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm
            width:w height:h mipmapped:NO];
        id<MTLTexture> tex=[_device newTextureWithDescriptor:desc];
        if (!tex) return nil;
        [tex replaceRegion:MTLRegionMake2D(0,0,w,h) mipmapLevel:0 withBytes:rgba bytesPerRow:w*4];
        [textures addObject:tex];
    }
    _textures=[textures copy];
    return self;
}

// Draw contiguous runs in painter order. All precipitation uses a single instanced draw.
- (id<MTLCommandBuffer>)encode:(const DDQuad *)quads count:(size_t)count
                        size:(NSSize)size pass:(MTLRenderPassDescriptor *)pass {
    if (!pass) return nil;
    pass.colorAttachments[0].loadAction=MTLLoadActionClear;
    pass.colorAttachments[0].clearColor=MTLClearColorMake(0,0,0,0);
    pass.colorAttachments[0].storeAction=MTLStoreActionStore;
    id<MTLCommandBuffer> cb=[_queue commandBuffer];
    id<MTLBuffer> data=count ? [_device newBufferWithBytes:quads length:count*sizeof(DDQuad) options:MTLResourceStorageModeShared] : nil;
    if (count && !data) return nil;
    id<MTLRenderCommandEncoder> encoder=[cb renderCommandEncoderWithDescriptor:pass];
    if (!encoder) return nil;
    [encoder setRenderPipelineState:_pipeline];
    float viewport[]={size.width,size.height};
    [encoder setVertexBytes:viewport length:sizeof(viewport) atIndex:1];
    for (size_t i=0;i<count;) {
        NSUInteger atlas=(NSUInteger)quads[i].paint[3];
        size_t end=i+1;
        while (end<count && (NSUInteger)quads[end].paint[3]==atlas) end++;
        [encoder setVertexBuffer:data offset:i*sizeof(DDQuad) atIndex:0];
        [encoder setFragmentTexture:_textures[atlas] atIndex:0];
        [encoder drawPrimitives:MTLPrimitiveTypeTriangleStrip vertexStart:0 vertexCount:4 instanceCount:end-i];
        i=end;
    }
    [encoder endEncoding];
    return cb;
}
@end

// Read back from a private texture via a shared buffer, including on discrete Intel Macs.
int32_t dd_compare(const DDQuad *quads,size_t count,uint8_t *pixels) {
    @autoreleasepool {
        if (!MTLCreateSystemDefaultDevice()) return 0;
        static DDRenderer *renderer;
        if (!renderer) renderer=[DDRenderer new];
        if (!renderer) return -1;
        MTLTextureDescriptor *desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatBGRA8Unorm
            width:800 height:480 mipmapped:NO];
        desc.usage=MTLTextureUsageRenderTarget;
        desc.storageMode=MTLStorageModePrivate;
        id<MTLTexture> target=[renderer.device newTextureWithDescriptor:desc];
        const NSUInteger pitch=3328; // 256-byte alignment
        id<MTLBuffer> out=[renderer.device newBufferWithLength:pitch*480 options:MTLResourceStorageModeShared];
        if (!out || !target) return -1;
        MTLRenderPassDescriptor *pass=[MTLRenderPassDescriptor renderPassDescriptor];
        pass.colorAttachments[0].texture=target;
        id<MTLCommandBuffer> cb=[renderer encode:quads count:count size:NSMakeSize(800,480) pass:pass];
        id<MTLBlitCommandEncoder> blit=[cb blitCommandEncoder];
        [blit copyFromTexture:target sourceSlice:0 sourceLevel:0 sourceOrigin:MTLOriginMake(0,0,0)
            sourceSize:MTLSizeMake(800,480,1) toBuffer:out destinationOffset:0 destinationBytesPerRow:pitch
            destinationBytesPerImage:pitch*480];
        [blit endEncoding];
        [cb commit];
        [cb waitUntilCompleted];
        if (cb.status!=MTLCommandBufferStatusCompleted) return -1;
        for (int y=0;y<480;y++) memcpy(pixels+y*3200,(uint8_t *)out.contents+y*pitch,3200);
        return 1;
    }
}

static NSPanel *panel(NSRect rect,NSInteger level,BOOL ignores) {
    NSPanel *p=[[NSPanel alloc] initWithContentRect:rect
        styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO];
    p.releasedWhenClosed=NO;
    p.opaque=NO;
    p.backgroundColor=NSColor.clearColor;
    p.hasShadow=NO;
    p.hidesOnDeactivate=NO;
    p.level=level;
    p.ignoresMouseEvents=ignores;
    p.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces |
        NSWindowCollectionBehaviorStationary | NSWindowCollectionBehaviorIgnoresCycle;
    return p;
}

#import "Widgets.h"
#import "Previews.h"

@interface DDButton : NSButton<NSDraggingSource>
@property BOOL vertical;
@property(strong) NSURL *application;
@end
@implementation DDButton
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (void)togglePin:(id)sender {
    NSString *app=DDAppIdentity(_application);
    if (app) DDSavePins(DDMovePin(DDPins(),app,nil,NO,[DDPins() containsObject:app]));
}

- (void)preview:(NSMenuItem *)sender {
    [DDPreviews.shared show:sender.representedObject];
}
- (NSMenu *)menuForEvent:(NSEvent *)event {
    NSString *app=DDAppIdentity(_application);
    if (!app) return [super menuForEvent:event];
    NSMenu *menu=[NSMenu new];
    BOOL pinned=[DDPins() containsObject:app];
    NSMenuItem *pin=[menu addItemWithTitle:pinned?@"Unpin from Dock":@"Pin to Dock"
                                     action:@selector(togglePin:) keyEquivalent:@""];
    pin.target=self;
    for (NSRunningApplication *running in [NSRunningApplication runningApplicationsWithBundleIdentifier:app]) {
        if (running.terminated) continue;
        NSMenuItem *preview=[menu addItemWithTitle:@"Preview windows…" action:@selector(preview:) keyEquivalent:@""];
        preview.representedObject=running;
        preview.target=self;
        break;
    }
    return menu;
}

- (void)rightMouseDown:(NSEvent *)event {
    NSMenu *menu=[self menuForEvent:event];
    if (menu) [NSMenu popUpContextMenu:menu withEvent:event forView:self];
    else [super rightMouseDown:event];
}

- (void)mouseDown:(NSEvent *)event {
    if (event.modifierFlags & NSEventModifierFlagControl) {
        [self rightMouseDown:event];
        return;
    }
    if (!_application) {
        [super mouseDown:event];
        return;
    }
    NSPoint start=event.locationInWindow;
    [self highlight:YES];
    for (;;) {
        NSEvent *next=[self.window nextEventMatchingMask:NSEventMaskLeftMouseDragged|NSEventMaskLeftMouseUp];
        if (!next || next.type==NSEventTypeLeftMouseUp) {
            [self highlight:NO];
            if (next && NSPointInRect([self convertPoint:next.locationInWindow fromView:nil],self.bounds))
                [self performClick:nil];
            return;
        }
        if (hypot(next.locationInWindow.x-start.x,next.locationInWindow.y-start.y)<5.) continue;
        [self highlight:NO];
        NSDraggingItem *item=[[NSDraggingItem alloc] initWithPasteboardWriter:_application];
        [item setDraggingFrame:self.bounds contents:self.image];
        [self beginDraggingSessionWithItems:@[item] event:next source:self];
        return;
    }
}

- (NSDragOperation)draggingSession:(NSDraggingSession *)session
        sourceOperationMaskForDraggingContext:(NSDraggingContext)context {
    return context==NSDraggingContextWithinApplication ? NSDragOperationMove : NSDragOperationNone;
}

- (NSString *)droppedApp:(id<NSDraggingInfo>)sender {
    NSArray *urls=[sender.draggingPasteboard readObjectsForClasses:@[NSURL.class]
        options:@{NSPasteboardURLReadingFileURLsOnlyKey:@YES}];
    return urls.count==1 ? DDAppIdentity(urls.firstObject) : nil;
}

- (NSDragOperation)draggingEntered:(id<NSDraggingInfo>)sender {
    if (![self droppedApp:sender]) return NSDragOperationNone;
    [self highlight:YES];
    return [sender.draggingSource isKindOfClass:DDButton.class] ? NSDragOperationMove : NSDragOperationCopy;
}
- (void)draggingExited:(id<NSDraggingInfo>)sender { [self highlight:NO]; }
- (void)draggingEnded:(id<NSDraggingInfo>)sender { [self highlight:NO]; }
- (BOOL)performDragOperation:(id<NSDraggingInfo>)sender {
    [self highlight:NO];
    NSString *app=[self droppedApp:sender];
    if (!app) return NO;
    NSPoint p=[self convertPoint:sender.draggingLocation fromView:nil];
    BOOL after=_vertical ? p.y>=NSMidY(self.bounds) : p.x>=NSMidX(self.bounds);
    DDSavePins(DDMovePin(DDPins(),app,DDAppIdentity(_application),after,NO));
    return YES;
}
- (void)launch:(id)sender {
    if (!_application) {dd_settings();return;}
    [NSWorkspace.sharedWorkspace openApplicationAtURL:_application
        configuration:[NSWorkspaceOpenConfiguration configuration] completionHandler:^(NSRunningApplication *app,NSError *error){
            if (error) NSLog(@"DriftDock launch: %@",error.localizedDescription);
        }];
}
@end

// AppKit also uses the view's opacity for occlusion, independently of CAMetalLayer.
@interface DDOverlay : MTKView
@end
@implementation DDOverlay
- (BOOL)isOpaque { return NO; }
@end

@interface DDDisplay : NSObject<MTKViewDelegate>
@property(strong) NSScreen *screen;
@property(strong) DDRenderer *renderer;
@property(strong) NSPanel *glass,*overlay;
@property(strong) DDWidgets *widgets;
@property(copy) NSArray<NSPanel *> *icons;
@property(strong) MTKView *view;
@property int32_t side;
@property void *scene;
@property double last;
@property BOOL pressed;
@property BOOL hidden;
@property BOOL paused;
@property BOOL primary;
@property(copy) NSArray *depthKey;
@property BOOL depthReady;
@property NSUInteger depthGeneration;
@property double nextWallpaperCheck;
@end
@implementation DDDisplay
- (instancetype)initWithScreen:(NSScreen *)screen side:(int32_t)side
                      renderer:(DDRenderer *)renderer apps:(NSArray<NSURL *> *)apps {
    if (!(self=[super init])) return nil;
    _screen=screen;
    _side=side;
    _renderer=renderer;
    _primary=screen==NSScreen.screens.firstObject;
    NSRect available=NSInsetRect(screen.visibleFrame,10,10);
    // Keep out of the system Dock's reserved area, including at a negative global origin.
    NSUInteger capacity=MAX(1,floor(((side?available.size.height:available.size.width)-16)/56));
    NSUInteger count=MIN(capacity,apps.count+1);
    CGFloat length=56*count+16;
    NSRect frame=NSMakeRect(NSMidX(available)-length/2,NSMinY(available),length,68);
    if (side) frame=NSMakeRect(side == -1 ? NSMinX(available) : NSMaxX(available)-68,NSMidY(available)-length/2,68,length);
    _glass=panel(frame,NSFloatingWindowLevel,YES);
    NSVisualEffectView *glass=[[NSVisualEffectView alloc] initWithFrame:NSMakeRect(0,0,frame.size.width,frame.size.height)];
    glass.material=NSVisualEffectMaterialHUDWindow;
    glass.blendingMode=NSVisualEffectBlendingModeBehindWindow;
    glass.state=NSVisualEffectStateActive;
    glass.wantsLayer=YES;
    glass.layer.cornerRadius=21;
    glass.layer.masksToBounds=YES;
    glass.layer.borderWidth=1/screen.backingScaleFactor;
    glass.layer.borderColor=[NSColor.whiteColor colorWithAlphaComponent:.36].CGColor;
    _glass.contentView=glass;
    NSMutableArray *icons=[NSMutableArray array];
    for (NSUInteger i=0;i<count;i++) {
        CGFloat pos=12+56*i;
        NSRect tile=NSMakeRect(frame.origin.x+(side?10:pos),frame.origin.y+(side?pos:10),48,48);
        NSPanel *icon=panel(tile,NSFloatingWindowLevel+1,NO);
        DDButton *button=[[DDButton alloc] initWithFrame:NSMakeRect(0,0,48,48)];
        button.bordered=NO;
        button.vertical=side!=0;
        [button registerForDraggedTypes:@[NSPasteboardTypeFileURL]];
        button.imagePosition=NSImageOnly;
        button.imageScaling=NSImageScaleProportionallyUpOrDown;
        if (i==count-1) {
            button.image=NSApp.applicationIconImage;
            button.toolTip=@"DriftDock Settings";
        } else {
            button.application=apps[i];
            button.image=[NSWorkspace.sharedWorkspace iconForFile:apps[i].path];
            button.toolTip=[NSFileManager.defaultManager displayNameAtPath:apps[i].path];
        }
        [button setAccessibilityLabel:button.toolTip];
        button.target=button;
        button.action=@selector(launch:);
        icon.contentView=button;
        [icons addObject:icon];
    }
    _icons=[icons copy];
    if (renderer) {
        _overlay=panel(screen.frame,NSFloatingWindowLevel+2,YES);
        _view=[[DDOverlay alloc] initWithFrame:NSMakeRect(0,0,screen.frame.size.width,screen.frame.size.height) device:renderer.device];
        _view.colorPixelFormat=MTLPixelFormatBGRA8Unorm;
        _view.clearColor=MTLClearColorMake(0,0,0,0);
        _view.autoResizeDrawable=YES;
        _view.preferredFramesPerSecond=60;
        _view.paused=YES;
        _view.wantsLayer=YES;
        _view.layer.opaque=NO;
        _view.layer.backgroundColor=NSColor.clearColor.CGColor;
        _overlay.contentView=_view;
        _scene=dd_create(screen.frame.size.width,screen.frame.size.height,arc4random());
        _view.delegate=self;
    }
    _hidden=YES;
    _paused=YES;
    return self;
}
- (void)dealloc {
    _view.paused=YES;
    _view.delegate=nil;
    [_overlay orderOut:nil];
    [_glass orderOut:nil];
    [_widgets.strip orderOut:nil];
    for (NSPanel *p in _icons) [p orderOut:nil];
    dd_destroy(_scene);
}
- (void)updateWallpaper:(BOOL)enabled windows:(NSArray *)windows {
    if (!_scene) return;
    if (!enabled) {
        if (_depthKey) {
            _depthGeneration++;
            dd_depth_apply(_scene,NULL);
        }
        _depthKey=nil;
        _depthReady=NO;
        return;
    }
    if (_paused) return;
    if (_depthReady) DDWeatherForeground(_scene,_screen,windows,_glass.frame);
    CFTimeInterval now=CACurrentMediaTime();
    if (now<_nextWallpaperCheck) return;
    _nextWallpaperCheck=now+20.;
    NSWorkspace *workspace=NSWorkspace.sharedWorkspace;
    NSURL *url=[workspace desktopImageURLForScreen:_screen];
    NSDictionary *options=[workspace desktopImageOptionsForScreen:_screen];
    NSNumber *scaling=options[NSWorkspaceDesktopImageScalingKey];
    NSImageScaling mode=scaling ? scaling.unsignedIntegerValue : NSImageScaleProportionallyUpOrDown;
    NSNumber *clipping=options[NSWorkspaceDesktopImageAllowClippingKey];
    BOOL clip=clipping ? clipping.boolValue : YES;
    BOOL valid=url.isFileURL && mode!=NSImageScaleNone &&
        [@[@"png",@"jpeg",@"jpg"] containsObject:url.pathExtension.lowercaseString];
    size_t w=round(_screen.frame.size.width),h=round(_screen.frame.size.height);
    NSDate *changed=nil;
    // A failed metadata read (including access being revoked) invalidates
    // the old terrain. Do not cache an unreadable file under a fake timestamp.
    if (valid) [url getResourceValue:&changed forKey:NSURLContentModificationDateKey error:NULL];
    NSArray *key=changed ? @[url,changed,@(w),@(h),@(mode),@(clip)] : nil;
    if ([_depthKey isEqual:key] || (!key && !_depthKey)) return;
    dd_depth_apply(_scene,NULL);
    _depthReady=NO;
    _depthKey=key;
    NSUInteger generation=++_depthGeneration;
    if (!key) return;
    __weak DDDisplay *owner=self;
    dispatch_async(DDDepthWorker(), ^{
        @autoreleasepool {
            if (!owner || ![NSUserDefaults.standardUserDefaults boolForKey:DDDepthKey]) return;
            DDDepthMap *wall=[DDMaps() objectForKey:key] ?: DDReadDepth(url,w,h,mode,clip);
            dispatch_async(dispatch_get_main_queue(), ^{
                DDDisplay *display=owner;
                // A -> B -> A and off -> on can reuse an identical URL and
                // timestamp. Only the latest request may repopulate the cache.
                if (!display || display.depthGeneration!=generation ||
                    ![NSUserDefaults.standardUserDefaults boolForKey:DDDepthKey]) return;
                if (!wall) {
                    display.depthKey=nil; // Retry at the next scheduled check.
                    return;
                }
                [DDMaps() setObject:wall forKey:key];
                dd_depth_apply(display.scene,wall.map);
                display.depthReady=YES;
            });
        }
    });
}
- (void)updateHidden:(BOOL)hidden paused:(BOOL)pause {
    if (_hidden!=hidden) {
        _hidden=hidden;
        if (hidden) [_glass orderOut:nil]; else [_glass orderFrontRegardless];
        for (NSPanel *icon in _icons) {
            if (hidden) [icon orderOut:nil]; else [icon orderFrontRegardless];
        }
    }
    BOOL stop=hidden || pause || !dd_enabled(_primary);
    if (stop!=_paused) {
        _paused=stop;
        _view.paused=stop;
        if (stop) [_overlay orderOut:nil];
        else { _last=0; [_overlay orderFrontRegardless]; }
    }
}
- (void)mtkView:(MTKView *)view drawableSizeWillChange:(CGSize)size {}
- (void)drawInMTKView:(MTKView *)view {
    if (_paused) return;
    @autoreleasepool {
        NSRect screen=_screen.frame,dock=_glass.frame;
        NSPoint mouse=NSEvent.mouseLocation;
        BOOL down=(NSEvent.pressedMouseButtons & 1)!=0;
        CFTimeInterval now=CACurrentMediaTime();
        NSDate *date=NSDate.date;
        NSDateComponents *calendar=[NSCalendar.currentCalendar components:NSCalendarUnitHour|NSCalendarUnitMonth fromDate:date];
        DDInputs input={
            screen.size.width,screen.size.height,
            _side ? NSMinY(dock)-NSMinY(screen) : NSMinX(dock)-NSMinX(screen),
            _side ? NSMaxY(dock)-NSMinY(screen) : NSMaxX(dock)-NSMinX(screen),
            _side<0 ? NSMaxX(dock)-NSMinX(screen) : _side>0 ? NSMaxX(screen)-NSMinX(dock) : NSMaxY(dock)-NSMinY(screen),
            _last ? now-_last : 1./60.,mouse.x-screen.origin.x,mouse.y-screen.origin.y,
            _side,down && !_pressed && NSPointInRect(mouse,screen),
            (uint32_t)calendar.hour,(uint32_t)calendar.month,(uint64_t)date.timeIntervalSince1970,
            NSMaxY(screen)-NSMaxY(_screen.visibleFrame)+(_widgets.strip.visible ? 42. : 0.),
            DDMedia.shared.player.playing
        };
        _last=now;
        _pressed=down;
        size_t n=0;
        const DDQuad *items=dd_frame(_scene,&input,&n);
        MTLRenderPassDescriptor *pass=view.currentRenderPassDescriptor;
        id<CAMetalDrawable> drawable=view.currentDrawable;
        if (!drawable || !pass) return;
        id<MTLCommandBuffer> cb=[_renderer encode:items count:n size:screen.size pass:pass];
        [cb presentDrawable:drawable];
        [cb commit];
    }
}
@end

// CGWindow bounds are in points with origin at the top left of the primary screen.
// Evaluate each screen independently, including a fullscreen app on a non-key display.
// CGWindowList is front-to-back. Only consider regular, visible windows at the centre.
static BOOL covered(NSScreen *screen,NSArray *windows) {
    NSRect s=screen.frame;
    CGRect box=CGRectMake(s.origin.x,NSMaxY(NSScreen.screens.firstObject.frame)-NSMaxY(s),s.size.width,s.size.height);
    CGPoint centre=CGPointMake(CGRectGetMidX(box),CGRectGetMidY(box));
    for (NSDictionary *info in windows) {
        if ([info[(__bridge NSString *)kCGWindowOwnerPID] intValue]==NSProcessInfo.processInfo.processIdentifier ||
            [info[(__bridge NSString *)kCGWindowLayer] intValue]!=0 ||
            [info[(__bridge NSString *)kCGWindowAlpha] doubleValue]<.95) continue;
        CGRect rect;
        if (CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)info[(__bridge NSString *)kCGWindowBounds],&rect)
            && CGRectContainsPoint(rect,centre)) return CGRectContainsRect(rect,CGRectInset(box,2,2));
    }
    return NO;
}

@interface DDHost : NSObject<NSMenuDelegate>
@property(strong) NSStatusItem *status;
@property(strong) DDSearch *launcher;
@property(strong) DDRenderer *renderer;
@property(copy) NSArray<DDDisplay *> *displays;
@property(strong) NSMenuItem *pauseItem,*loginItem,*depthItem,*widgetsItem,*mediaItem;
@property int32_t side;
@property BOOL manual;
@property BOOL sleeping;
@end

@implementation DDHost
- (void)refresh:(id)sender {
    NSArray *windows=nil;
    if (!_sleeping) {
        windows=CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly |
            kCGWindowListExcludeDesktopElements,kCGNullWindowID));
    }
    // Retire already displayed thumbnails too, not just pending callbacks.
    DDPreviews *previews=DDPreviews.shared;
    if (previews.panel && (previews.app.terminated ||
        (previews.showingImages && !CGPreflightScreenCaptureAccess()))) [previews.panel close];
    BOOL visible=NO;
    BOOL depth=[NSUserDefaults.standardUserDefaults boolForKey:DDDepthKey];
    BOOL widgets=[NSUserDefaults.standardUserDefaults boolForKey:DDStripKey];
    for (DDDisplay *d in _displays) {
        [d updateHidden:_sleeping || covered(d.screen,windows) paused:_manual];
        [d updateWallpaper:depth windows:windows];
        if (widgets && !d.widgets) d.widgets=[[DDWidgets alloc] initWithScreen:d.screen];
        [d.widgets refresh:d.hidden || !widgets];
        visible |= !d.paused || d.widgets.strip.visible;
    }
    dd_weather_tick(visible);
}
- (void)rebuild:(id)sender {
    NSWorkspace *workspace=NSWorkspace.sharedWorkspace;
    NSMutableOrderedSet<NSURL *> *apps=[NSMutableOrderedSet orderedSet];
    for (NSString *identifier in DDPins()) {
        NSURL *url=[workspace URLForApplicationWithBundleIdentifier:identifier];
        if (url) [apps addObject:url];
    }
    for (NSRunningApplication *app in workspace.runningApplications) {
        if (app.activationPolicy==NSApplicationActivationPolicyRegular && app.bundleURL &&
            app.processIdentifier!=NSProcessInfo.processInfo.processIdentifier) [apps addObject:app.bundleURL];
    }
    NSMutableArray *displays=[NSMutableArray array];
    for (NSScreen *screen in NSScreen.screens) {
        DDDisplay *d=[[DDDisplay alloc] initWithScreen:screen side:_side renderer:_renderer apps:apps.array];
        [displays addObject:d];
    }
    self.displays=displays;
    [self refresh:nil];
}
- (void)sleepChanged:(NSNotification *)note {
    _sleeping=[note.name isEqualToString:NSWorkspaceScreensDidSleepNotification];
    if (_sleeping) [DDPreviews.shared.panel close];
    for (DDDisplay *display in _displays) display.nextWallpaperCheck=0;
    [self refresh:nil];
}
- (void)search:(id)sender {
    if (!_launcher) _launcher=[DDSearch new];
    [_launcher show];
}
- (void)settings:(id)sender { [NSApp activateIgnoringOtherApps:YES]; dd_settings(); }
- (void)toggleWidgets:(id)sender {
    BOOL enabled=![NSUserDefaults.standardUserDefaults boolForKey:DDStripKey];
    [NSUserDefaults.standardUserDefaults setBool:enabled forKey:DDStripKey];
    [self refresh:nil];
}
- (void)chooseWallpaper:(id)sender {
    NSScreen *screen=NSScreen.screens.firstObject;
    if (!screen) return;
    NSOpenPanel *picker=NSOpenPanel.openPanel;
    picker.allowedContentTypes=@[UTTypeJPEG,UTTypePNG];
    picker.canChooseDirectories=NO;
    picker.allowsMultipleSelection=NO;
    picker.prompt=@"Set Wallpaper";
    picker.message=@"Set a static image on the primary display";
    [NSApp activateIgnoringOtherApps:YES];
    if ([picker runModal]!=NSModalResponseOK || !picker.URL) return;
    NSError *error=nil;
    NSDictionary *options=@{NSWorkspaceDesktopImageScalingKey:@(NSImageScaleProportionallyUpOrDown),
                            NSWorkspaceDesktopImageAllowClippingKey:@YES};
    if (![NSWorkspace.sharedWorkspace setDesktopImageURL:picker.URL forScreen:screen options:options error:&error]) {
        if (error) [[NSAlert alertWithError:error] runModal];
        return;
    }
    for (DDDisplay *display in _displays) display.nextWallpaperCheck=0;
    [self refresh:nil];
}
- (void)toggleDepth:(id)sender {
    BOOL enabled=![NSUserDefaults.standardUserDefaults boolForKey:DDDepthKey];
    [NSUserDefaults.standardUserDefaults setBool:enabled forKey:DDDepthKey];
    if (!enabled) [DDMaps() removeAllObjects];
    for (DDDisplay *display in _displays) display.nextWallpaperCheck=0;
    [self refresh:nil];
}
- (void)pause:(id)sender {
    _manual=!_manual;
    _status.button.image=[NSImage imageWithSystemSymbolName:(_manual ? @"pause.circle" : @"snowflake")
        accessibilityDescription:@"DriftDock"];
    [self refresh:nil];
}
- (void)quit:(id)sender { dd_quit(); }
- (void)login:(id)sender {
    SMAppService *service=SMAppService.mainAppService;
    if (service.status==SMAppServiceStatusRequiresApproval) {
        [SMAppService openSystemSettingsLoginItems];
        return;
    }
    NSError *error=nil;
    BOOL ok=service.status==SMAppServiceStatusEnabled ? [service unregisterAndReturnError:&error]
                                                      : [service registerAndReturnError:&error];
    if (!ok && error) [[NSAlert alertWithError:error] runModal];
    else if (service.status==SMAppServiceStatusRequiresApproval) [SMAppService openSystemSettingsLoginItems];
}
- (void)menuNeedsUpdate:(NSMenu *)menu {
    _widgetsItem.state=[NSUserDefaults.standardUserDefaults boolForKey:DDStripKey] ? NSControlStateValueOn : NSControlStateValueOff;
    _mediaItem.title=DDMedia.shared.player.playing ? @"Pause audio" : @"Play audio";
    _depthItem.state=[NSUserDefaults.standardUserDefaults boolForKey:DDDepthKey] ? NSControlStateValueOn : NSControlStateValueOff;
    _pauseItem.title=_manual ? @"Resume effects" : @"Pause effects";
    SMAppServiceStatus state=SMAppService.mainAppService.status;
    _loginItem.state=state==SMAppServiceStatusEnabled ? NSControlStateValueOn : NSControlStateValueOff;
    _loginItem.title=state==SMAppServiceStatusRequiresApproval ? @"Approve in Login Items…" : @"Open at Login";
}
- (void)start {
    _renderer=[DDRenderer new];
    _status=[NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
    _status.button.image=[NSImage imageWithSystemSymbolName:@"snowflake" accessibilityDescription:@"DriftDock"];
    _status.button.toolTip=@"DriftDock";
    NSMenu *menu=[NSMenu new];
    menu.delegate=self;
    [menu addItemWithTitle:@"Search…" action:@selector(search:) keyEquivalent:@"f"];
    [menu addItemWithTitle:@"DriftDock Settings…" action:@selector(settings:) keyEquivalent:@","];
    _widgetsItem=[menu addItemWithTitle:@"Top bar and widgets" action:@selector(toggleWidgets:) keyEquivalent:@""];
    [menu addItemWithTitle:@"Open audio files…" action:@selector(open:) keyEquivalent:@""].target=DDMedia.shared;
    _mediaItem=[menu addItemWithTitle:@"Play audio" action:@selector(toggle:) keyEquivalent:@""];
    _mediaItem.target=DDMedia.shared;
    _pauseItem=[menu addItemWithTitle:@"Pause effects" action:@selector(pause:) keyEquivalent:@""];
    if (!_renderer) {
        _pauseItem.action=NULL;
        _pauseItem.enabled=NO;
        [menu addItemWithTitle:@"Metal unavailable" action:NULL keyEquivalent:@""];
    }
    [menu addItemWithTitle:@"Set Primary Wallpaper…" action:@selector(chooseWallpaper:) keyEquivalent:@""];
    _depthItem=[menu addItemWithTitle:@"Snow depth from wallpaper" action:@selector(toggleDepth:) keyEquivalent:@""];
    _depthItem.toolTip=@"Local static JPEG or PNG. Analysis runs on this Mac.";
    _loginItem=[menu addItemWithTitle:@"Open at Login" action:@selector(login:) keyEquivalent:@""];
    [menu addItem:NSMenuItem.separatorItem];
    [menu addItemWithTitle:@"Quit DriftDock" action:@selector(quit:) keyEquivalent:@"q"];
    for (NSMenuItem *item in menu.itemArray) if (item.action && !item.target) item.target=self;
    _status.menu=menu;
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(rebuild:)
        name:NSApplicationDidChangeScreenParametersNotification object:nil];
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(rebuild:) name:DDPinsChanged object:nil];
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(search:) name:DDSearchRequested object:nil];
    NSNotificationCenter *events=NSWorkspace.sharedWorkspace.notificationCenter;
    for (NSString *name in @[NSWorkspaceDidLaunchApplicationNotification,NSWorkspaceDidTerminateApplicationNotification]) {
        [events addObserver:self selector:@selector(rebuild:) name:name object:nil];
    }
    for (NSString *name in @[NSWorkspaceActiveSpaceDidChangeNotification,NSWorkspaceDidActivateApplicationNotification]) {
        [events addObserver:self selector:@selector(refresh:) name:name object:nil];
    }
    for (NSString *name in @[NSWorkspaceScreensDidSleepNotification,NSWorkspaceScreensDidWakeNotification]) {
        [events addObserver:self selector:@selector(sleepChanged:) name:name object:nil];
    }
    [self rebuild:nil];
    NSTimer *timer=[NSTimer timerWithTimeInterval:.65 target:self selector:@selector(refresh:) userInfo:nil repeats:YES];
    timer.tolerance=.1;
    [NSRunLoop.mainRunLoop addTimer:timer forMode:NSRunLoopCommonModes];
}
@end

static DDHost *host;
bool dd_start(int32_t side) {
    host=[DDHost new];
    host.side=side;
    [host start];
    return host.status.button!=nil;
}
void dd_side(int32_t side) {
    if (host.side!=side) {host.side=side; [host rebuild:nil];}
}

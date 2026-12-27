#import <AppKit/AppKit.h>
#import <ImageIO/ImageIO.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

extern void *dd_depth_read(size_t,size_t,const uint8_t *,size_t);
extern void dd_depth_free(void *),dd_depth_apply(void *,const void *);
extern void dd_foreground(void *,const float (*)[4],size_t);

static NSString *const DDDepthKey=@"DriftDock.WallpaperDepth";

@interface DDDepthMap : NSObject
@property void *map;
@end
@implementation DDDepthMap
- (void)dealloc { dd_depth_free(_map); }
@end

// Read only the original local still image, with no screen or window capture.
// ImageIO applies EXIF orientation. The bitmap uses top-down RGBX at one pixel per point.
static DDDepthMap *DDReadDepth(NSURL *url, size_t w, size_t h, NSImageScaling mode, BOOL clip) {
    if (w<320 || h<240 || w>8192 || h>8192 || w*h>12000000) return nil;
    NSNumber *regular=nil,*local=nil;
    if (![url getResourceValue:&local forKey:NSURLVolumeIsLocalKey error:NULL] || !local.boolValue ||
        ![url getResourceValue:&regular forKey:NSURLIsRegularFileKey error:NULL] || !regular.boolValue) return nil;
    CGImageSourceRef src=CGImageSourceCreateWithURL((__bridge CFURLRef)url,NULL);
    if (!src) return nil;
    NSDictionary *options=@{(__bridge NSString *)kCGImageSourceCreateThumbnailFromImageAlways:@YES,
                            (__bridge NSString *)kCGImageSourceCreateThumbnailWithTransform:@YES,
                            (__bridge NSString *)kCGImageSourceThumbnailMaxPixelSize:@(MAX(w,h))};
    CGImageRef image=CGImageSourceGetCount(src)==1 ?
        CGImageSourceCreateThumbnailAtIndex(src,0,(__bridge CFDictionaryRef)options) : NULL;
    CFRelease(src);
    if (!image) return nil;
    NSMutableData *data=[NSMutableData dataWithLength:w*h*4];
    CGColorSpaceRef space=CGColorSpaceCreateDeviceRGB();
    CGContextRef ctx=CGBitmapContextCreate(data.mutableBytes,w,h,8,w*4,space,
        kCGImageAlphaNoneSkipLast|kCGBitmapByteOrder32Big);
    CGColorSpaceRelease(space);
    if (!ctx) { CGImageRelease(image); return nil; }
    CGFloat iw=CGImageGetWidth(image),ih=CGImageGetHeight(image);
    CGFloat scale=clip ? MAX(w/iw,h/ih) : MIN(w/iw,h/ih);
    if (mode==NSImageScaleProportionallyDown) scale=MIN(1.,scale);
    CGFloat width=mode==NSImageScaleAxesIndependently?w:iw*scale;
    CGFloat height=mode==NSImageScaleAxesIndependently?h:ih*scale;
    CGContextDrawImage(ctx,CGRectMake((w-width)/2,(h-height)/2,width,height),image);
    CGContextRelease(ctx);
    CGImageRelease(image);
    DDDepthMap *result=[DDDepthMap new];
    result.map=dd_depth_read(w,h,data.bytes,data.length);
    return result.map ? result : nil;
}

static NSCache *DDMaps(void) {
    static NSCache *maps;
    static dispatch_once_t once;
    dispatch_once(&once,^{ maps=[NSCache new]; maps.countLimit=3; });
    return maps;
}

static dispatch_queue_t DDDepthWorker(void) {
    static dispatch_queue_t queue;
    static dispatch_once_t once;
    dispatch_once(&once,^{
        queue=dispatch_queue_create("DriftDock.depth",
            dispatch_queue_attr_make_with_qos_class(DISPATCH_QUEUE_SERIAL,QOS_CLASS_UTILITY,0));
    });
    return queue;
}

// Use existing CGWindow bounds only. Convert the top-left primary coordinate space
// into the bottom-left coordinates of the current simulation before masking snow.
static void DDWeatherForeground(void *scene, NSScreen *screen, NSArray *windows, NSRect dock) {
    NSRect s=screen.frame;
    CGFloat top=NSMaxY(NSScreen.screens.firstObject.frame);
    float frames[256][4]={{NSMinX(dock)-NSMinX(s),NSMinY(dock)-NSMinY(s),
                           NSMaxX(dock)-NSMinX(s),NSMaxY(dock)-NSMinY(s)}};
    size_t n=1;
    for (NSDictionary *info in windows) {
        if (n==256) break;
        if ([info[(__bridge NSString *)kCGWindowOwnerPID] intValue]==NSProcessInfo.processInfo.processIdentifier ||
            [info[(__bridge NSString *)kCGWindowLayer] intValue]!=0 ||
            [info[(__bridge NSString *)kCGWindowAlpha] doubleValue]<.8) continue;
        CGRect rect;
        if (!CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)info[(__bridge NSString *)kCGWindowBounds],&rect)) continue;
        rect.origin.y=top-CGRectGetMaxY(rect);
        rect=CGRectIntersection(s,rect);
        if (CGRectIsEmpty(rect)) continue;
        frames[n][0]=CGRectGetMinX(rect)-NSMinX(s); frames[n][1]=CGRectGetMinY(rect)-NSMinY(s);
        frames[n][2]=CGRectGetMaxX(rect)-NSMinX(s); frames[n][3]=CGRectGetMaxY(rect)-NSMinY(s);
        n++;
    }
    dd_foreground(scene,frames,n);
}

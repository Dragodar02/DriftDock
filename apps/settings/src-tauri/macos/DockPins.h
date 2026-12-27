#import <AppKit/AppKit.h>

// Store identities, never a launch command. A missing app keeps its slot until reinstalled.
static NSString *const DDPinsKey=@"DriftDock.PinnedBundles";
static NSNotificationName const DDPinsChanged=@"DriftDock.PinsChanged";

static NSArray<NSString *> *DDPins(void) {
    return [NSUserDefaults.standardUserDefaults stringArrayForKey:DDPinsKey] ?:
        @[@"com.apple.finder",@"com.apple.Safari",@"com.apple.mail",@"com.apple.Terminal"];
}

static NSArray<NSString *> *DDMovePin(NSArray<NSString *> *old, NSString *app,
                                      NSString *target, BOOL after, BOOL remove) {
    if (!app.length || [app isEqualToString:target]) return old;
    NSMutableArray *pins=[old mutableCopy];
    [pins removeObject:app];
    if (!remove) {
        NSUInteger slot=target ? [pins indexOfObject:target] : NSNotFound;
        if (slot==NSNotFound) slot=pins.count;
        else if (after) slot++;
        [pins insertObject:app atIndex:slot];
    }
    return pins;
}

static NSString *DDAppIdentity(NSURL *url) {
    if (!url.isFileURL || ![url.pathExtension.lowercaseString isEqualToString:@"app"]) return nil;
    NSBundle *bundle=[NSBundle bundleWithURL:url];
    if (!bundle.bundleIdentifier.length || !bundle.executableURL ||
        ![[bundle objectForInfoDictionaryKey:@"CFBundlePackageType"] isEqual:@"APPL"] ||
        [bundle.bundleIdentifier isEqualToString:NSBundle.mainBundle.bundleIdentifier]) return nil;
    // Refuse ambiguous copies that would open a different bundle via Launch Services.
    NSURL *registered=[NSWorkspace.sharedWorkspace URLForApplicationWithBundleIdentifier:bundle.bundleIdentifier];
    if (![registered.URLByResolvingSymlinksInPath.path isEqual:url.URLByResolvingSymlinksInPath.path]) return nil;
    return bundle.bundleIdentifier;
}

static void DDSavePins(NSArray<NSString *> *pins) {
    if ([pins isEqualToArray:DDPins()]) return;
    [NSUserDefaults.standardUserDefaults setObject:pins forKey:DDPinsKey];
    // Finish the active AppKit drag/menu before replacing panels on every screen.
    dispatch_async(dispatch_get_main_queue(), ^{
        [NSNotificationCenter.defaultCenter postNotificationName:DDPinsChanged object:nil];
    });
}

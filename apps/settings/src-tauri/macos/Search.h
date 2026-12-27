#import "DockPins.h"
#include <stdbool.h>

extern void dd_settings(void);
extern bool dd_calculate(const char *, char *, size_t);

static NSInteger DDSearchRank(NSString *name, NSString *query) {
    if (!query.length) return 2;
    NSRange found=[name rangeOfString:query options:NSCaseInsensitiveSearch|NSDiacriticInsensitiveSearch];
    if (found.location==NSNotFound) return NSNotFound;
    if (found.location) return 2;
    return found.length==name.length ? 0 : 1;
}

// Do not launch arbitrary paths from the index. Only Applications and already
// running or pinned applications are launchable. Files are revealed in Finder.
static NSArray<NSURL *> *DDCatalog(void) {
    NSFileManager *fm=NSFileManager.defaultManager;
    NSMutableArray *found=[NSMutableArray array];
    for (NSString *path in @[@"/Applications",@"/Applications/Utilities",@"/System/Applications",
                             @"/System/Applications/Utilities",[@"~/Applications" stringByExpandingTildeInPath]]) {
        NSArray *items=[fm contentsOfDirectoryAtURL:[NSURL fileURLWithPath:path isDirectory:YES]
            includingPropertiesForKeys:nil options:NSDirectoryEnumerationSkipsHiddenFiles error:NULL];
        for (NSURL *url in items) {
            if ([url.pathExtension.lowercaseString isEqual:@"app"] && [NSBundle bundleWithURL:url].executableURL)
                [found addObject:url];
        }
    }
    return found;
}

@interface DDSearch : NSObject<NSSearchFieldDelegate, NSWindowDelegate>
@property(strong) NSPanel *panel;
@property(strong) NSSearchField *field;
@property(strong) NSTextField *hint;
@property(copy) NSArray<NSButton *> *rows;
@property(copy) NSArray<NSURL *> *apps,*files;
@property(strong) NSMetadataQuery *query;
@property NSInteger selected;
@property(copy) NSString *answer;
@property NSUInteger generation;
@end

@implementation DDSearch
- (void)cancelLookup {
    [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(lookup) object:nil];
    if (_query) {
        [NSNotificationCenter.defaultCenter removeObserver:self name:NSMetadataQueryDidFinishGatheringNotification object:_query];
        [_query stopQuery];
        _query=nil;
    }
}
- (void)windowWillClose:(NSNotification *)note {
    // This reusable panel keeps its cells alive across searches. Drop file
    // URLs, paths, query results and stale selection as soon as it closes.
    _generation++;
    [self cancelLookup];
    _files=@[];
    _apps=@[];
    _selected=-1;
    _answer=nil;
    _field.stringValue=@"";
    for (NSButton *button in _rows) {
        ((NSCell *)button.cell).representedObject=nil;
        button.title=@"";
        button.toolTip=nil;
        button.hidden=YES;
    }
}
- (void)choose:(id)sender {
    if (sender==_field) {
        if (_selected<0) return;
        sender=_rows[_selected];
    }
    id value=[(NSCell *)[sender cell] representedObject];
    if (!value) return;
    BOOL file=[_files containsObject:value];
    [_panel close];
    if ([value isEqual:@"settings"]) dd_settings();
    else if ([value isEqual:@"answer"]) {
        [NSPasteboard.generalPasteboard clearContents];
        [NSPasteboard.generalPasteboard setString:_answer forType:NSPasteboardTypeString];
    } else if (file || ![_apps containsObject:value]) {
        [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[value]];
    } else {
        [NSWorkspace.sharedWorkspace openApplicationAtURL:value
            configuration:[NSWorkspaceOpenConfiguration configuration] completionHandler:nil];
    }
}
- (void)select:(NSInteger)which {
    _selected=which;
    for (NSButton *button in _rows) button.state=button.tag==which ? NSControlStateValueOn : NSControlStateValueOff;
}
- (BOOL)control:(NSControl *)control textView:(NSTextView *)view doCommandBySelector:(SEL)action {
    if (action==@selector(cancelOperation:)) { [_panel close]; return YES; }
    if (action==@selector(insertNewline:)) { [self choose:_field]; return YES; }
    if (action==@selector(moveUp:) || action==@selector(moveDown:)) {
        NSInteger next=_selected+(action==@selector(moveUp:) ? -1 : 1);
        if (next>=0 && next<(NSInteger)_rows.count && !_rows[next].hidden) [self select:next];
        return YES;
    }
    return NO;
}
- (void)reload {
    NSString *q=[_field.stringValue stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet];
    NSMutableArray *hits=[NSMutableArray array];
    char result[96];
    if (q.length<=512 && dd_calculate(q.UTF8String,result,sizeof(result))) {
        _answer=[NSString stringWithUTF8String:result];
        [hits addObject:@"answer"];
    }
    if (q.length && DDSearchRank(@"DriftDock Settings Налаштування",q)!=NSNotFound)
        [hits addObject:@"settings"];
    NSFileManager *fm=NSFileManager.defaultManager;
    for (NSInteger rank=0;rank<=2;rank++) {
        for (NSURL *url in _apps) {
            if (hits.count>=(_files.count?5:9)) break;
            NSString *name=[fm displayNameAtPath:url.path].stringByDeletingPathExtension;
            if (DDSearchRank(name,q)==rank) [hits addObject:url];
        }
    }
    [hits addObjectsFromArray:_files];
    id previous=_selected>=0 ? [_rows[_selected].cell representedObject] : nil;
    NSUInteger cursor=previous ? [hits indexOfObject:previous] : NSNotFound;
    for (NSButton *button in _rows) {
        button.hidden=button.tag>=(NSInteger)hits.count;
        ((NSCell *)button.cell).representedObject=nil;
        if (button.hidden) continue;
        id value=hits[button.tag];
        ((NSCell *)button.cell).representedObject=value;
        button.toolTip=nil;
        if ([value isEqual:@"answer"]) button.title=[@"Copy result    " stringByAppendingString:_answer];
        else if ([value isEqual:@"settings"]) button.title=@"DriftDock Settings…";
        else {
            NSURL *url=value;
            NSString *title=[fm displayNameAtPath:url.path];
            if ([_files containsObject:url]) title=[@"Show in Finder    " stringByAppendingString:title];
            button.title=title;
            button.toolTip=url.path;
        }
    }
    [self select:!hits.count ? -1 : cursor<_rows.count ? (NSInteger)cursor : 0];
    _hint.stringValue=_query ? @"Searching Spotlight…" : hits.count ? @"↑ ↓   Select     Return   Open     Esc   Close" : @"No results";
}
- (void)found:(NSNotification *)notification {
    if (notification.object!=_query) return;
    [_query disableUpdates];
    NSMutableArray *files=[NSMutableArray array];
    for (NSUInteger i=0;i<MIN(_query.resultCount,100) && files.count<9;i++) {
        NSString *path=[[_query resultAtIndex:i] valueForAttribute:NSMetadataItemPathKey];
        if (!path.length || [path.pathExtension.lowercaseString isEqual:@"app"]) continue;
        [files addObject:[NSURL fileURLWithPath:path]];
    }
    _files=files;
    [_query enableUpdates];
    [self cancelLookup];
    [self reload];
}
- (void)lookup {
    _query=[NSMetadataQuery new];
    _query.searchScopes=@[NSMetadataQueryUserHomeScope];
    _query.predicate=[NSPredicate predicateWithFormat:@"%K CONTAINS[cd] %@",NSMetadataItemFSNameKey,_field.stringValue];
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(found:)
        name:NSMetadataQueryDidFinishGatheringNotification object:_query];
    if (![_query startQuery]) [self cancelLookup];
    [self reload];
}
- (void)controlTextDidChange:(NSNotification *)note {
    [self cancelLookup];
    _files=@[];
    _selected=-1;
    [self reload];
    if (_field.stringValue.length>=2 && _field.stringValue.length<=128 && ![_field.stringValue hasPrefix:@"="])
        [self performSelector:@selector(lookup) withObject:nil afterDelay:.25];
}
- (void)show {
    if (!_panel) {
        _panel=[[NSPanel alloc] initWithContentRect:NSMakeRect(0,0,510,406)
            styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable backing:NSBackingStoreBuffered defer:NO];
        _panel.releasedWhenClosed=NO;
        _panel.title=@"DriftDock";
        _panel.level=NSFloatingWindowLevel+4;
        _panel.delegate=self;
        _panel.collectionBehavior=NSWindowCollectionBehaviorMoveToActiveSpace;
        _field=[[NSSearchField alloc] initWithFrame:NSMakeRect(15,359,480,30)];
        _field.placeholderString=@"Apps, settings, files or calculations";
        _field.delegate=self;
        [_panel.contentView addSubview:_field];
        NSMutableArray *rows=[NSMutableArray array];
        for (int i=0;i<9;i++) {
            NSButton *b=[NSButton buttonWithTitle:@"" target:self action:@selector(choose:)];
            [b setButtonType:NSButtonTypePushOnPushOff];
            b.frame=NSMakeRect(15,317-i*35,480,32);
            b.tag=i;
            b.alignment=NSTextAlignmentLeft;
            [(NSCell *)b.cell setLineBreakMode:NSLineBreakByTruncatingMiddle];
            [_panel.contentView addSubview:b];
            [rows addObject:b];
        }
        _rows=rows;
        _hint=[NSTextField labelWithString:@""];
        _hint.frame=NSMakeRect(18,9,474,20);
        _hint.textColor=NSColor.secondaryLabelColor;
        [_panel.contentView addSubview:_hint];
    }
    NSMutableOrderedSet *active=[NSMutableOrderedSet orderedSet];
    for (NSString *identifier in DDPins()) {
        NSURL *url=[NSWorkspace.sharedWorkspace URLForApplicationWithBundleIdentifier:identifier];
        if (url) [active addObject:url];
    }
    for (NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications)
        if (app.activationPolicy==NSApplicationActivationPolicyRegular && app.bundleURL) [active addObject:app.bundleURL];
    NSUInteger token=++_generation;
    _apps=active.array;
    [self controlTextDidChange:nil];
    [NSApp activateIgnoringOtherApps:YES];
    [_panel center];
    [_panel makeKeyAndOrderFront:nil];
    [_panel makeFirstResponder:_field];
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0), ^{
        NSArray *catalog=DDCatalog();
        dispatch_async(dispatch_get_main_queue(), ^{
            if (!self.panel.visible || self.generation!=token) return;
            [active addObjectsFromArray:catalog];
            self.apps=active.array;
            [self reload];
        });
    });
}
@end

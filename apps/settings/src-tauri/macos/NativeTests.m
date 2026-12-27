// No windows, persistent preferences, network or permissions are used by these tests.
#import "DockPins.h"
#include <assert.h>

int main(void) {
    @autoreleasepool {
        NSArray *abc=@[@"a",@"b",@"c"];
        assert(([DDMovePin(abc,@"a",@"c",YES,NO) isEqual:@[@"b",@"c",@"a"]]));
        assert(([DDMovePin(abc,@"c",@"a",NO,NO) isEqual:@[@"c",@"a",@"b"]]));
        assert(([DDMovePin(abc,@"b",nil,NO,YES) isEqual:@[@"a",@"c"]]));
        assert(([DDMovePin(abc,@"x",@"running",NO,NO) isEqual:@[@"a",@"b",@"c",@"x"]]));
        assert(([DDMovePin(abc,@"c",@"c",YES,NO) isEqual:abc]));
        assert(([DDMovePin(@[],@"a",nil,NO,NO) isEqual:@[@"a"]]));
        assert(!DDAppIdentity([NSURL URLWithString:@"https://example.invalid/foo.app"]));
        assert(!DDAppIdentity([NSURL fileURLWithPath:@"/bin/sh"]));
    }
    return 0;
}

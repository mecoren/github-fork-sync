#import <Foundation/Foundation.h>
#if __has_include(<NativeGfsCoreSpec/NativeGfsCoreSpec.h>)
#import <NativeGfsCoreSpec/NativeGfsCoreSpec.h>
#else
#import "NativeGfsCoreSpec.h"
#endif

@interface GfsCore : NSObject <NativeGfsCoreSpec>
@end

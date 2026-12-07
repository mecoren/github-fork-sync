#import "GfsCore.h"

#import <Security/Security.h>
#import <UIKit/UIKit.h>

#include <memory>

#include "gfs_rn.h"

namespace {

NSString *const kService = @"ai.githubforksync.rn";
NSString *const kAccount = @"vault-key";

NSString *JsonError(NSString *message) {
  NSDictionary *payload = @{@"ok" : @NO, @"error" : message ?: @"未知错误"};
  NSData *data = [NSJSONSerialization dataWithJSONObject:payload options:0 error:nil];
  if (data == nil) {
    return @"{\"ok\":false,\"error\":\"JSON 序列化失败\"}";
  }
  return [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
}

NSString *TakeString(char *text) {
  if (text == nullptr) {
    return nil;
  }
  NSString *value = [NSString stringWithUTF8String:text];
  gfs_app_free_string(text);
  return value ?: @"";
}

NSData *LoadOrCreateVaultKey(void) {
  NSDictionary *query = @{
    (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
    (__bridge id)kSecAttrService : kService,
    (__bridge id)kSecAttrAccount : kAccount,
    (__bridge id)kSecReturnData : @YES,
    (__bridge id)kSecMatchLimit : (__bridge id)kSecMatchLimitOne,
  };
  CFTypeRef result = NULL;
  OSStatus status = SecItemCopyMatching((__bridge CFDictionaryRef)query, &result);
  if (status == errSecSuccess && result != NULL) {
    NSData *data = (__bridge_transfer NSData *)result;
    if (data.length == 32) {
      return data;
    }
    NSDictionary *deleteQuery = @{
      (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
      (__bridge id)kSecAttrService : kService,
      (__bridge id)kSecAttrAccount : kAccount,
    };
    SecItemDelete((__bridge CFDictionaryRef)deleteQuery);
  }

  uint8_t bytes[32];
  if (SecRandomCopyBytes(kSecRandomDefault, sizeof(bytes), bytes) != errSecSuccess) {
    return nil;
  }
  NSData *data = [NSData dataWithBytes:bytes length:sizeof(bytes)];
  NSDictionary *addQuery = @{
    (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
    (__bridge id)kSecAttrService : kService,
    (__bridge id)kSecAttrAccount : kAccount,
    (__bridge id)kSecValueData : data,
    (__bridge id)kSecAttrAccessible :
        (__bridge id)kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
  };
  status = SecItemAdd((__bridge CFDictionaryRef)addQuery, NULL);
  if (status != errSecSuccess && status != errSecDuplicateItem) {
    return nil;
  }
  return data;
}

NSString *DataDirectory(void) {
  NSArray<NSString *> *paths = NSSearchPathForDirectoriesInDomains(
      NSApplicationSupportDirectory, NSUserDomainMask, YES);
  NSString *base = paths.firstObject ?: NSTemporaryDirectory();
  NSString *dir = [base stringByAppendingPathComponent:@"github-fork-sync"];
  [[NSFileManager defaultManager] createDirectoryAtPath:dir
                            withIntermediateDirectories:YES
                                             attributes:nil
                                                  error:nil];
  [[NSFileManager defaultManager]
      createDirectoryAtPath:[dir stringByAppendingPathComponent:@"logs"]
 withIntermediateDirectories:YES
                  attributes:nil
                       error:nil];
  return dir;
}

NSString *ArgValue(NSString *flag) {
  NSArray<NSString *> *args = NSProcessInfo.processInfo.arguments;
  NSUInteger index = [args indexOfObject:flag];
  if (index != NSNotFound && index + 1 < args.count) {
    return args[index + 1];
  }
  return nil;
}

BOOL HasFlag(NSString *flag) {
  return [NSProcessInfo.processInfo.arguments containsObject:flag];
}

NSDictionary *LaunchOptionsDictionary(void) {
  NSString *page = ArgValue(@"--page");
  NSString *theme = ArgValue(@"--theme");
  NSString *scenario = ArgValue(@"--scenario");
  return @{
    @"fixture" : @(HasFlag(@"--fixture")),
    @"page" : page ?: [NSNull null],
    @"theme" : theme ?: [NSNull null],
    @"scenario" : scenario ?: [NSNull null],
  };
}

NSString *JsonString(NSDictionary *dictionary) {
  NSData *data = [NSJSONSerialization dataWithJSONObject:dictionary options:0 error:nil];
  if (data == nil) {
    return @"{}";
  }
  return [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
}

}  // namespace

@implementation GfsCore {
  GfsRnApp *_handle;
}

- (void)dealloc {
  if (_handle != nullptr) {
    gfs_app_destroy(_handle);
    _handle = nullptr;
  }
}

- (void)invalidate {
  if (_handle != nullptr) {
    gfs_app_destroy(_handle);
    _handle = nullptr;
  }
}

- (NSString *)create:(NSString *)optionsJson {
  if (_handle != nullptr) {
    gfs_app_destroy(_handle);
    _handle = nullptr;
  }

  NSData *key = LoadOrCreateVaultKey();
  if (key == nil) {
    return JsonError(@"无法读取 iOS Keychain 数据密钥");
  }

  NSDictionary *options = @{};
  NSData *optionsData = [optionsJson dataUsingEncoding:NSUTF8StringEncoding];
  if (optionsData != nil) {
    id parsed = [NSJSONSerialization JSONObjectWithData:optionsData options:0 error:nil];
    if ([parsed isKindOfClass:[NSDictionary class]]) {
      options = parsed;
    }
  }

  NSString *dataDir = DataDirectory();
  NSMutableDictionary *config = [@{
    @"settings_path" : [dataDir stringByAppendingPathComponent:@"settings.json"],
    @"vault_path" : [dataDir stringByAppendingPathComponent:@"tokens.dat"],
    @"log_dir" : [dataDir stringByAppendingPathComponent:@"logs"],
    @"vault_key" : ({
      const uint8_t *bytes = (const uint8_t *)key.bytes;
      NSMutableArray *values = [NSMutableArray arrayWithCapacity:32];
      for (NSUInteger index = 0; index < 32; index += 1) {
        [values addObject:@(bytes[index])];
      }
      values;
    }),
    @"page" : ArgValue(@"--page") ?: @"repos",
    @"fixture" : @(HasFlag(@"--fixture")),
    @"viewport_width" : options[@"viewportWidth"] ?: @390,
  } mutableCopy];
  NSString *theme = ArgValue(@"--theme");
  if (theme != nil) {
    config[@"theme"] = theme;
  }

  NSString *configJson = JsonString(config);
  _handle = gfs_app_create(configJson.UTF8String);
  if (_handle == nullptr) {
    return JsonError(TakeString(gfs_app_last_error()) ?: @"Rust 核心初始化失败");
  }
  NSString *initial = TakeString(gfs_app_initial(_handle));
  return initial ?: JsonError(@"Rust 核心没有返回初始快照");
}

- (NSString *)call:(NSString *)method argsJson:(NSString *)argsJson {
  if (_handle == nullptr) {
    return JsonError(@"应用尚未初始化");
  }
  return TakeString(gfs_app_call(_handle, method.UTF8String, argsJson.UTF8String))
      ?: JsonError(@"桥接调用失败");
}

- (NSString *)meta {
  if (_handle == nullptr) {
    return JsonError(@"应用尚未初始化");
  }
  return TakeString(gfs_app_meta(_handle)) ?: JsonError(@"meta 失败");
}

- (NSString *)rows {
  if (_handle == nullptr) {
    return JsonError(@"应用尚未初始化");
  }
  return TakeString(gfs_app_rows(_handle)) ?: JsonError(@"rows 失败");
}

- (BOOL)pump {
  return _handle != nullptr && gfs_app_pump(_handle);
}

- (NSString *)effects {
  if (_handle == nullptr) {
    return JsonError(@"应用尚未初始化");
  }
  return TakeString(gfs_app_effects(_handle)) ?: JsonError(@"effects 失败");
}

- (double)scrollTarget {
  if (_handle == nullptr) {
    return -1;
  }
  return (double)gfs_app_scroll_target(_handle);
}

- (void)destroy {
  if (_handle != nullptr) {
    gfs_app_destroy(_handle);
    _handle = nullptr;
  }
}

- (NSString *)launchOptions {
  return JsonString(LaunchOptionsDictionary());
}

- (NSString *)appVersion {
  return TakeString(gfs_app_version()) ?: @"0.1.0";
}

- (NSString *)navPages {
  return TakeString(gfs_app_nav_pages()) ?: @"{\"ok\":false,\"error\":\"navPages\"}";
}

- (void)setSystemBars:(BOOL)dark {
  // iOS 状态栏由系统与 Info.plist 控制；与 GPUI 的桌面系统栏无对应关系。
  (void)dark;
}

- (std::shared_ptr<facebook::react::TurboModule>)getTurboModule:
    (const facebook::react::ObjCTurboModule::InitParams &)params {
  return std::make_shared<facebook::react::NativeGfsCoreSpecJSI>(params);
}

@end

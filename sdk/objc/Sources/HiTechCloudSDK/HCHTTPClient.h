#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

typedef void (^HCCompletionBlock)(NSDictionary * _Nullable result, NSError * _Nullable error);

/// SDK version and base URLs (v1 paths already start with /api).
FOUNDATION_EXPORT NSString * const HCSDKVersion;
FOUNDATION_EXPORT NSString * const HCBaseURLProduction;
FOUNDATION_EXPORT NSString * const HCBaseURLOTE;
FOUNDATION_EXPORT NSErrorDomain const HCErrorDomain;
/// Error codes in HCErrorDomain.
typedef NS_ENUM(NSInteger, HCErrorCode) {
    HCErrorEndpointNotAvailable = 1, ///< endpoint is not part of the HiTechCloud User API
    HCErrorInvalidArgument = 2,      ///< missing path parameter or unsupported value
};

/// Paths contain {name} placeholders filled from `params` (e.g. @{@"id": @123}); the remaining
/// entries are the query string (GET/DELETE) or the JSON body (POST/PUT).
@interface HCHTTPClient : NSObject

@property (nonatomic, strong, readonly) NSString *baseUrl;
@property (nonatomic, strong, nullable) NSString *token;

- (instancetype)initWithBaseUrl:(NSString *)baseUrl
                         token:(nullable NSString *)token
                        timeout:(NSTimeInterval)timeout
                     maxRetries:(NSInteger)maxRetries;

- (void)request:(NSString *)method path:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion;
- (void)get:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion;
- (void)post:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion;
- (void)put:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion;
- (void)delete:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion;

/// Calls completion with an HCErrorEndpointNotAvailable error; sends no request.
+ (void)unavailable:(NSString *)message completion:(HCCompletionBlock)completion;

@end

NS_ASSUME_NONNULL_END

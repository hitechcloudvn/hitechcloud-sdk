#import "HCEmailMfaV2.h"

@interface HCEmailMfaV2 ()
@property (nonatomic, strong) HCHTTPClient *httpClient;
@end

@implementation HCEmailMfaV2

- (instancetype)initWithHttpClient:(HCHTTPClient *)httpClient {
    self = [super init];
    if (self) { _httpClient = httpClient; }
    return self;
}

- (void)getMfaStatus:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET email_mfa_v2/status/{user_type}/{user_id} (use the client area)" completion:completion];
}

- (void)sendCode:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST email_mfa_v2/send (use the client area)" completion:completion];
}

- (void)verifyCode:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST email_mfa_v2/verify (use the client area)" completion:completion];
}

- (void)listActiveCodes:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET email_mfa_v2/list/{user_type}/{user_id} (use the client area)" completion:completion];
}

- (void)revokeAllCodes:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST email_mfa_v2/revokeall (use the client area)" completion:completion];
}

- (void)disableMfa:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST email_mfa_v2/disable (use the client area)" completion:completion];
}

@end

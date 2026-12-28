#import "HCPasskeyV2.h"

@interface HCPasskeyV2 ()
@property (nonatomic, strong) HCHTTPClient *httpClient;
@end

@implementation HCPasskeyV2

- (instancetype)initWithHttpClient:(HCHTTPClient *)httpClient {
    self = [super init];
    if (self) { _httpClient = httpClient; }
    return self;
}

- (void)getMfaStatus:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET passkeyv2/status/{user_type}/{user_id} (use the client area)" completion:completion];
}

- (void)listCredentials:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET passkeyv2/credentials/{user_type}/{user_id} (use the client area)" completion:completion];
}

- (void)deleteCredential:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST passkeyv2/credentials/{user_type}/{user_id}/delete (use the client area)" completion:completion];
}

- (void)sendEmailOtp:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST passkeyv2/email_otp/send (use the client area)" completion:completion];
}

- (void)verifyEmailOtp:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST passkeyv2/email_otp/verify (use the client area)" completion:completion];
}

- (void)disableMfa:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST passkeyv2/disable/{user_type}/{user_id} (use the client area)" completion:completion];
}

@end

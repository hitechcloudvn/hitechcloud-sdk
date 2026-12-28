#import "HCProxmoxBackup.h"

@interface HCProxmoxBackup ()
@property (nonatomic, strong) HCHTTPClient *httpClient;
@end

@implementation HCProxmoxBackup

- (instancetype)initWithHttpClient:(HCHTTPClient *)httpClient {
    self = [super init];
    if (self) { _httpClient = httpClient; }
    return self;
}

- (void)getConnectionInfo:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)" completion:completion];
}

- (void)getCredentials:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)" completion:completion];
}

- (void)getUsage:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)" completion:completion];
}

- (void)getMetrics:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)" completion:completion];
}

- (void)listSnapshots:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)" completion:completion];
}

- (void)listGroups:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)" completion:completion];
}

- (void)changePassword:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)" completion:completion];
}

- (void)rotateToken:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)" completion:completion];
}

- (void)revokeToken:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)" completion:completion];
}

@end

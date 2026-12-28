#import "HCCloudInstance.h"

@interface HCCloudInstance ()
@property (nonatomic, strong) HCHTTPClient *httpClient;
@end

@implementation HCCloudInstance

- (instancetype)initWithHttpClient:(HCHTTPClient *)httpClient {
    self = [super init];
    if (self) { _httpClient = httpClient; }
    return self;
}

- (void)listVms:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms" params:params completion:completion];
}

- (void)createVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient post:@"/api/service/{id}/vms" params:params completion:completion];
}

- (void)getVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms/{vmid}" params:params completion:completion];
}

- (void)destroyVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient delete:@"/api/service/{id}/vms/{vmid}" params:params completion:completion];
}

- (void)resizeVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient put:@"/api/service/{id}/vms/{vmid}" params:params completion:completion];
}

- (void)stopVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient post:@"/api/service/{id}/vms/{vmid}/stop" params:params completion:completion];
}

- (void)startVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient post:@"/api/service/{id}/vms/{vmid}/start" params:params completion:completion];
}

- (void)rebootVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient post:@"/api/service/{id}/vms/{vmid}/reboot" params:params completion:completion];
}

- (void)resetPassword:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient post:@"/api/service/{id}/vms/{vmid}/resetpwd" params:params completion:completion];
}

- (void)rebuildVm:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient post:@"/api/service/{id}/vms/{vmid}/rebuild" params:params completion:completion];
}

- (void)listVmIps:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms/{vmid}/ips" params:params completion:completion];
}

- (void)assignIp:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/ips (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)" completion:completion];
}

- (void)listInterfaces:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms/{vmid}/interfaces" params:params completion:completion];
}

- (void)getCpuUsage:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms/{vmid}/usage/cpu" params:params completion:completion];
}

- (void)getNetworkUsage:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms/{vmid}/usage/net" params:params completion:completion];
}

- (void)getDiskUsage:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/usage/disk (use the client area)" completion:completion];
}

- (void)listDisks:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/storage (use the client area)" completion:completion];
}

- (void)resizeDisk:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: PUT service/{id}/vms/{vmid}/storage/{diskid} (use the client area)" completion:completion];
}

- (void)listIsoImages:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/images (use the client area)" completion:completion];
}

- (void)addIsoImage:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST service/{id}/images (use the client area)" completion:completion];
}

- (void)listAvailableIps:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self.httpClient get:@"/api/service/{id}/vms/{vmid}/ips" params:params completion:completion];
}

- (void)removeIp:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: DELETE service/{id}/vms/{vmid}/ips/{ipid} (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)" completion:completion];
}

- (void)getRdns:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))" completion:completion];
}

- (void)updateRdns:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))" completion:completion];
}

- (void)rebuildNetwork:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rebuild_network (use the client area)" completion:completion];
}

@end

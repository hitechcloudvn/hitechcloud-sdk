#import "HCVneidekyc.h"

@interface HCVneidekyc ()
@property (nonatomic, strong) HCHTTPClient *httpClient;
@end

@implementation HCVneidekyc

- (instancetype)initWithHttpClient:(HCHTTPClient *)httpClient {
    self = [super init];
    if (self) { _httpClient = httpClient; }
    return self;
}

- (void)startPersonalEkyc:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)" completion:completion];
}

- (void)getEkycSession:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)" completion:completion];
}

- (void)listClientSessions:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)" completion:completion];
}

- (void)uploadFile:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)" completion:completion];
}

- (void)submitEkyc:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)" completion:completion];
}

- (void)cancelSession:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)" completion:completion];
}

- (void)acceptEkyc:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)" completion:completion];
}

- (void)rejectEkyc:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)" completion:completion];
}

- (void)lookupOrganization:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)" completion:completion];
}

- (void)startOrgVerification:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)" completion:completion];
}

- (void)getOrganization:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)" completion:completion];
}

- (void)acceptOrganization:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)" completion:completion];
}

- (void)rejectOrganization:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)" completion:completion];
}

- (void)uploadSignedPdf:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)" completion:completion];
}

- (void)getSignedPdf:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)" completion:completion];
}

- (void)getClientStatus:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [HCHTTPClient unavailable:@"not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)" completion:completion];
}

@end

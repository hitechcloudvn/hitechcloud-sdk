#import "HCHTTPClient.h"

NSString * const HCSDKVersion = @"2.3.0";
NSString * const HCBaseURLProduction = @"https://api.hitechcloud.vn";
NSString * const HCBaseURLOTE = @"https://ote.hitechcloud.vn";
NSErrorDomain const HCErrorDomain = @"vn.hitechcloud.sdk";

@interface HCHTTPClient ()
@property (nonatomic, strong) NSURLSession *session;
@property (nonatomic, assign) NSInteger maxRetries;
@end

@implementation HCHTTPClient

- (instancetype)initWithBaseUrl:(NSString *)baseUrl
                         token:(nullable NSString *)token
                        timeout:(NSTimeInterval)timeout
                     maxRetries:(NSInteger)maxRetries {
    self = [super init];
    if (self) {
        _baseUrl = baseUrl;
        _token = token;
        _maxRetries = maxRetries;
        NSURLSessionConfiguration *config = [NSURLSessionConfiguration defaultSessionConfiguration];
        config.timeoutIntervalForRequest = timeout;
        _session = [NSURLSession sessionWithConfiguration:config];
    }
    return self;
}

+ (NSError *)errorWithCode:(HCErrorCode)code message:(NSString *)message {
    return [NSError errorWithDomain:HCErrorDomain code:code userInfo:@{NSLocalizedDescriptionKey: message}];
}

+ (void)unavailable:(NSString *)message completion:(HCCompletionBlock)completion {
    completion(nil, [self errorWithCode:HCErrorEndpointNotAvailable message:message]);
}

- (NSDictionary *)headers {
    NSMutableDictionary *h = [@{
        @"Content-Type": @"application/json",
        @"Accept": @"application/json",
        @"User-Agent": [@"hitechcloud-sdk-objc/" stringByAppendingString:HCSDKVersion]
    } mutableCopy];
    if (_token) h[@"Authorization"] = [NSString stringWithFormat:@"Bearer %@", _token];
    return h;
}

static NSString *HCPowerAction(NSString *value) {
    NSDictionary *map = @{@"poweron": @"poweron", @"on": @"poweron", @"start": @"poweron",
                          @"poweroff": @"poweroff", @"off": @"poweroff", @"stop": @"poweroff", @"shutdown": @"poweroff",
                          @"reboot": @"reboot", @"restart": @"reboot", @"reset": @"reboot"};
    return map[value.lowercaseString];
}

- (void)request:(NSString *)method path:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    NSMutableDictionary *rest = [(params ?: @{}) mutableCopy];
    NSMutableString *filled = [path mutableCopy];
    NSRegularExpression *re = [NSRegularExpression regularExpressionWithPattern:@"\\{([A-Za-z_][A-Za-z0-9_]*)\\}" options:0 error:nil];
    for (NSTextCheckingResult *m in [re matchesInString:path options:0 range:NSMakeRange(0, path.length)]) {
        NSString *key = [path substringWithRange:[m rangeAtIndex:1]];
        id raw = rest[key];
        NSString *value = raw ? [NSString stringWithFormat:@"%@", raw] : @"";
        if (value.length == 0) {
            completion(nil, [HCHTTPClient errorWithCode:HCErrorInvalidArgument
                                                message:[NSString stringWithFormat:@"missing path parameter '%@' for %@", key, path]]);
            return;
        }
        if ([key isEqualToString:@"action"]) {
            NSString *action = HCPowerAction(value);
            if (!action) {
                completion(nil, [HCHTTPClient errorWithCode:HCErrorInvalidArgument
                                                    message:[NSString stringWithFormat:@"unsupported power action '%@' (use poweron, poweroff or reboot)", value]]);
                return;
            }
            value = action;
        }
        NSString *encoded = [value stringByAddingPercentEncodingWithAllowedCharacters:NSCharacterSet.URLPathAllowedCharacterSet];
        [filled replaceOccurrencesOfString:[NSString stringWithFormat:@"{%@}", key] withString:encoded options:0 range:NSMakeRange(0, filled.length)];
        [rest removeObjectForKey:key];
    }
    NSURLComponents *components = [NSURLComponents componentsWithString:[self.baseUrl stringByAppendingString:filled]];
    BOOL hasBody = [method isEqualToString:@"POST"] || [method isEqualToString:@"PUT"];
    if (!hasBody && rest.count > 0) {
        NSMutableArray *items = [NSMutableArray array];
        [rest enumerateKeysAndObjectsUsingBlock:^(id key, id value, BOOL *stop) {
            [items addObject:[NSURLQueryItem queryItemWithName:[key description] value:[value description]]];
        }];
        components.queryItems = items;
    }
    NSMutableURLRequest *request = [NSMutableURLRequest requestWithURL:components.URL];
    request.HTTPMethod = method;
    [self.headers enumerateKeysAndObjectsUsingBlock:^(id key, id value, BOOL *stop) {
        [request addValue:value forHTTPHeaderField:key];
    }];
    if (hasBody) request.HTTPBody = [NSJSONSerialization dataWithJSONObject:rest options:0 error:nil];
    [[self.session dataTaskWithRequest:request completionHandler:^(NSData *data, NSURLResponse *response, NSError *error) {
        if (error) { completion(nil, error); return; }
        completion([NSJSONSerialization JSONObjectWithData:data options:0 error:nil], nil);
    }] resume];
}

- (void)get:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self request:@"GET" path:path params:params completion:completion];
}

- (void)post:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self request:@"POST" path:path params:params completion:completion];
}

- (void)put:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self request:@"PUT" path:path params:params completion:completion];
}

- (void)delete:(NSString *)path params:(nullable NSDictionary *)params completion:(HCCompletionBlock)completion {
    [self request:@"DELETE" path:path params:params completion:completion];
}

@end

# HTTP client for HiTechCloud API (v1 Julia SDK)
#
# Paths contain {name} placeholders filled from the keyword arguments of each call,
# e.g. get_service_details(client.services; id = 123). The remaining keywords are the
# query string (GET/DELETE) or the JSON body (POST/PUT).

const SDK_VERSION = "2.3.0"
# v1 paths already start with /api
const BASE_URL_PRODUCTION = "https://api.hitechcloud.vn"
const BASE_URL_OTE = "https://ote.hitechcloud.vn"

"Raised by methods whose endpoint is not part of the HiTechCloud User API."
struct EndpointNotAvailableError <: Exception
    msg::String
end
Base.showerror(io::IO, e::EndpointNotAvailableError) = print(io, "EndpointNotAvailableError: ", e.msg)

hc_unavailable(msg::AbstractString) = throw(EndpointNotAvailableError(msg))

mutable struct HttpClient
    base_url::String
    token::Union{String,Nothing}
    timeout::Int
    max_retries::Int
end

function HttpClient(;
    base_url::String = BASE_URL_PRODUCTION,
    token::Union{String,Nothing} = nothing,
    timeout::Int = 30,
    max_retries::Int = 3
)
    HttpClient(base_url, token, timeout, max_retries)
end

set_token!(c::HttpClient, t::String) = (c.token = t)

function _headers(c::HttpClient)
    h = ["Content-Type" => "application/json", "Accept" => "application/json",
         "User-Agent" => "hitechcloud-sdk-julia/$(SDK_VERSION)"]
    c.token !== nothing && push!(h, "Authorization" => "Bearer $(c.token)")
    h
end

const _POWER_ACTIONS = Dict("poweron" => "poweron", "on" => "poweron", "start" => "poweron",
    "poweroff" => "poweroff", "off" => "poweroff", "stop" => "poweroff", "shutdown" => "poweroff",
    "reboot" => "reboot", "restart" => "reboot", "reset" => "reboot")

# Fill {name} placeholders; returns (path, remaining Dict{String,Any}).
function _fill_path(path::String, params::AbstractDict)
    rest = Dict{String,Any}(string(k) => v for (k, v) in params if v !== nothing)
    for m in collect(eachmatch(r"\{([A-Za-z_][A-Za-z0-9_]*)\}", path))
        key = m.captures[1]
        haskey(rest, key) || throw(ArgumentError("missing path parameter '$key' for $path"))
        value = string(pop!(rest, key))
        if key == "action"
            haskey(_POWER_ACTIONS, lowercase(value)) ||
                throw(ArgumentError("unsupported power action '$value' (use poweron, poweroff or reboot)"))
            value = _POWER_ACTIONS[lowercase(value)]
        end
        path = replace(path, "{$key}" => HTTP.escapeuri(value))
    end
    path, rest
end

function http_request(c::HttpClient, method::String, path::String; params::AbstractDict = Dict())
    p, rest = _fill_path(path, params)
    url = c.base_url * p
    if method in ("GET", "DELETE")
        if !isempty(rest)
            url *= "?" * join(["$(HTTP.escapeuri(k))=$(HTTP.escapeuri(string(v)))" for (k, v) in rest], "&")
        end
        resp = HTTP.request(method, url, _headers(c); readtimeout = c.timeout)
    else
        resp = HTTP.request(method, url, _headers(c), JSON.json(rest); readtimeout = c.timeout)
    end
    JSON.parse(String(resp.body))
end

http_get(c::HttpClient, path::String; params::AbstractDict = Dict()) = http_request(c, "GET", path; params = params)
http_post(c::HttpClient, path::String; params::AbstractDict = Dict()) = http_request(c, "POST", path; params = params)
http_put(c::HttpClient, path::String; params::AbstractDict = Dict()) = http_request(c, "PUT", path; params = params)
http_delete(c::HttpClient, path::String; params::AbstractDict = Dict()) = http_request(c, "DELETE", path; params = params)

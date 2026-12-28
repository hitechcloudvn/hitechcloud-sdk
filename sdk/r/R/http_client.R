#' Base URLs of the HiTechCloud User API (v1 paths already start with /api)
#' @export
HC_BASE_URL_PRODUCTION <- "https://api.hitechcloud.vn"
#' @export
HC_BASE_URL_OTE <- "https://ote.hitechcloud.vn"
#' SDK version
#' @export
HC_SDK_VERSION <- "2.3.0"

`%||%` <- function(a, b) if (is.null(a)) b else a

#' Raise the error used for endpoints that are not part of the HiTechCloud User API
#' @param message Error message
#' @keywords internal
hc_unavailable <- function(message) {
  stop(structure(class = c("hitechcloud_endpoint_not_available", "error", "condition"),
                 list(message = message, call = NULL)))
}

# Fill {name} placeholders from args (a named list); returns list(path, rest).
hc_fill_path <- function(path, args) {
  args <- args %||% list()
  names_in_path <- regmatches(path, gregexpr("\\{[A-Za-z_][A-Za-z0-9_]*\\}", path))[[1]]
  for (ph in names_in_path) {
    key <- substr(ph, 2, nchar(ph) - 1)
    value <- args[[key]]
    if (is.null(value) || identical(as.character(value), "")) {
      stop(sprintf("missing path parameter '%s' for %s", key, path), call. = FALSE)
    }
    value <- as.character(value)
    if (key == "action") {
      aliases <- c(poweron = "poweron", on = "poweron", start = "poweron",
                   poweroff = "poweroff", off = "poweroff", stop = "poweroff", shutdown = "poweroff",
                   reboot = "reboot", restart = "reboot", reset = "reboot")
      norm <- aliases[tolower(value)]
      if (is.na(norm)) stop(sprintf("unsupported power action '%s' (use poweron, poweroff or reboot)", value), call. = FALSE)
      value <- unname(norm)
    }
    path <- gsub(ph, utils::URLencode(value, reserved = TRUE), path, fixed = TRUE)
    args[[key]] <- NULL
  }
  list(path = path, rest = args)
}

#' HTTP Client for HiTechCloud API
#'
#' Path placeholders such as {id} are filled from the named arguments of each call
#' (e.g. `getServiceDetails(client$services, id = 123)`); the remaining arguments are the
#' query string (GET/DELETE) or the JSON body (POST/PUT).
#' @param base_url API base URL (HC_BASE_URL_PRODUCTION or HC_BASE_URL_OTE)
#' @param token = NULL
#' @param timeout Request timeout in seconds
#' @param max_retries Maximum retry attempts
#' @return HttpClient object
#' @export
HttpClient <- function(base_url = HC_BASE_URL_PRODUCTION, token = NULL, timeout = 30, max_retries = 3) {
  env <- new.env(parent = emptyenv())
  env$base_url <- base_url
  env$token <- token
  env$timeout <- timeout
  env$max_retries <- max_retries

  env$request <- function(method, path, args = NULL) {
    filled <- hc_fill_path(path, args)
    req <- httr2::request(paste0(env$base_url, filled$path)) |>
      httr2::req_headers("Content-Type" = "application/json", "Accept" = "application/json",
                         "User-Agent" = paste0("hitechcloud-sdk-r/", HC_SDK_VERSION)) |>
      httr2::req_timeout(env$timeout) |>
      httr2::req_method(method)
    if (!is.null(env$token)) req <- httr2::req_auth_bearer_token(req, env$token)
    if (method %in% c("GET", "DELETE")) {
      if (length(filled$rest) > 0) req <- httr2::req_url_query(req, !!!filled$rest)
    } else {
      req <- httr2::req_body_json(req, if (length(filled$rest) > 0) filled$rest else structure(list(), names = character(0)))
    }
    httr2::resp_body_json(httr2::req_perform(req))
  }

  env$get <- function(path, params = NULL) env$request("GET", path, params)
  env$post <- function(path, body = NULL) env$request("POST", path, body)
  env$put <- function(path, body = NULL) env$request("PUT", path, body)
  env$delete <- function(path, params = NULL) env$request("DELETE", path, params)

  class(env) <- "HttpClient"
  env
}

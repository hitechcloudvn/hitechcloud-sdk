(ns hitechcloud.sdk.http-client
  "HTTP client for the HiTechCloud User API (v1 Clojure SDK).
  Paths contain {name} placeholders filled from the params map of each call,
  e.g. (services/get_service_details client {:id 123}). Remaining params are the
  query string (GET/DELETE) or the JSON body (POST/PUT)."
  (:require [clj-http.client :as http]
            [cheshire.core :as json]
            [clojure.string :as str])
  (:import [java.net URLEncoder]))

(def sdk-version "2.3.0")
;; v1 paths already start with /api
(def base-url-production "https://api.hitechcloud.vn")
(def base-url-ote "https://ote.hitechcloud.vn")

(defn make-client [& {:keys [base-url token timeout max-retries]
                       :or {base-url base-url-production timeout 30 max-retries 3}}]
  {:base-url base-url :token token :timeout timeout :max-retries max-retries})

(defn unavailable
  "Throws for endpoints that are not part of the HiTechCloud User API (no request is sent)."
  [message]
  (throw (ex-info message {:type :hitechcloud/endpoint-not-available})))

(def ^:private power-actions
  {"poweron" "poweron" "on" "poweron" "start" "poweron"
   "poweroff" "poweroff" "off" "poweroff" "stop" "poweroff" "shutdown" "poweroff"
   "reboot" "reboot" "restart" "reboot" "reset" "reboot"})

(defn fill-path
  "Returns [path remaining-params]."
  [path params]
  (reduce
   (fn [[p rest] [ph k]]
     (let [kw (keyword k)
           v (or (get rest kw) (get rest k))]
       (when (or (nil? v) (= "" (str v)))
         (throw (ex-info (str "missing path parameter '" k "' for " path) {:type :hitechcloud/argument})))
       (let [v (if (= k "action")
                 (or (power-actions (str/lower-case (str v)))
                     (throw (ex-info (str "unsupported power action '" v "' (use poweron, poweroff or reboot)")
                                     {:type :hitechcloud/argument})))
                 (str v))]
         [(str/replace p ph (str/replace (URLEncoder/encode v "UTF-8") "+" "%20"))
          (dissoc rest kw k)])))
   [path (or params {})]
   (re-seq #"\{([A-Za-z_][A-Za-z0-9_]*)\}" path)))

(defn- headers [client]
  (let [h {"Content-Type" "application/json" "Accept" "application/json"
           "User-Agent" (str "hitechcloud-sdk-clojure/" sdk-version)}]
    (if-let [t (:token client)] (assoc h "Authorization" (str "Bearer " t)) h)))

(defn- request [client method path params]
  (let [[p rest] (fill-path path params)
        url (str (:base-url client) p)
        opts (cond-> {:headers (headers client) :as :json :method method :url url}
               (#{:get :delete} method) (assoc :query-params rest)
               (#{:post :put} method) (assoc :body (json/generate-string rest)))]
    (:body (http/request opts))))

(defn http-get [client path & [params]] (request client :get path params))
(defn http-post [client path & [body]] (request client :post path body))
(defn http-put [client path & [body]] (request client :put path body))
(defn http-delete [client path & [params]] (request client :delete path params))

(** Notifications: manage notification preferences *)

(** GET /api/notifications - List all notifications *)
let list client params =
  Http_client.get client "/api/notifications" params

(** GET /api/notifications/new - Return only new portal notifications *)
let list_new client params =
  Http_client.get client "/api/notifications/new" params

(** PUT /api/notifications/{id}/ack - Mark notification as read *)
let acknowledge client params =
  Http_client.put client "/api/notifications/{id}/ack" params


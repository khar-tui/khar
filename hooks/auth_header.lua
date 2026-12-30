-- Add an Authorization header to every outgoing request.
-- Header names are normalized to lowercase by the HTTP layer.
function on_request(url, headers)
    headers["authorization"] = "Bearer REPLACE_ME"
end

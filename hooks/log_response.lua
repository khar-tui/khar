-- Print the response status and body length in bytes.
function on_response(status, body)
    print(string.format("response status=%d body_length=%d", status, #body))
end

import base64

# A sign-in token from Larkspur's identity provider, copied from the
# tracking app's test log. Its signature is a placeholder, and nothing
# here checks it: decoding a token never does.
token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJrbW9yaSIsIm5hbWUiOiJLZW5qaSBNb3JpIiwicm9sZSI6ImZpbmFuY2Utb3BzIiwiaXNzIjoiaHR0cHM6Ly9sb2dpbi5sYXJrc3B1ci1mcmVpZ2h0LmV4YW1wbGUiLCJhdWQiOiJ0cmFja2luZy1hcHAiLCJwaWN0dXJlIjoiaHR0cHM6Ly9sYXJrc3B1ci1mcmVpZ2h0LmV4YW1wbGUvc3RhZmY_aWQ9NCIsImlhdCI6MTc5Mzc1MDQwMCwiZXhwIjoxNzkzNzU0MDAwLCJqdGkiOiJhM2Y5In0.bHNrX3Rlc3RfUDFhY2VoMGxkZXJTMWduYXR1cmVYOXEy"

# Your code: print the payload (the middle part), decoded, exactly.
payload = token.split(".")[1]
pad = "=" * (-len(payload) % 4)
print(base64.urlsafe_b64decode(payload + pad).decode("utf-8"))

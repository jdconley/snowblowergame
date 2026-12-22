import CryptoKit
import Foundation
// asc METHOD PATH [BODY-FILE]: one App Store Connect request, response JSON on stdout.
let e = ProcessInfo.processInfo.environment, a = CommandLine.arguments
func b64(_ d: Data) -> String { d.base64EncodedString().replacingOccurrences(of: "+", with: "-").replacingOccurrences(of: "/", with: "_").replacingOccurrences(of: "=", with: "") }
let key = try P256.Signing.PrivateKey(pemRepresentation: String(contentsOfFile: e["ASC_KEY_PATH"]!, encoding: .utf8))
let now = Int(Date().timeIntervalSince1970)
let head = try b64(JSONSerialization.data(withJSONObject: ["alg": "ES256", "kid": e["ASC_KEY_ID"]!, "typ": "JWT"]))
let body = try b64(JSONSerialization.data(withJSONObject: ["iss": e["ASC_ISSUER_ID"]!, "aud": "appstoreconnect-v1", "iat": now - 30, "exp": now + 600]))
let token = head + "." + body + "." + b64(try key.signature(for: Data((head + "." + body).utf8)).rawRepresentation)
var r = URLRequest(url: URL(string: "https://api.appstoreconnect.apple.com" + a[2])!)
r.httpMethod = a[1]
r.setValue("Bearer " + token, forHTTPHeaderField: "Authorization")
if a.count > 3 { r.setValue("application/json", forHTTPHeaderField: "Content-Type"); r.httpBody = try Data(contentsOf: URL(fileURLWithPath: a[3])) }
let (d, resp) = try await URLSession.shared.data(for: r)
FileHandle.standardError.write(Data("HTTP \((resp as! HTTPURLResponse).statusCode)\n".utf8))
FileHandle.standardOutput.write(d)

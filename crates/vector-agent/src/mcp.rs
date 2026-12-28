//! The Model Context Protocol, as far as a tools-only server over stdio speaks it: one JSON-RPC
//! message per line, `initialize`, `ping`, `tools/list` and `tools/call`.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};

/// Newest first; a client asking for none of these is answered with the first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// Longest message accepted, so a runaway client can't grow one line without end.
const LINE_CAP: u64 = 16 * 1024 * 1024;
/// How long calls still running get to answer once the client has closed its end.
const DRAIN: std::time::Duration = std::time::Duration::from_secs(30);

pub const PARSE_ERROR: i32 = -32700;
pub const INVALID_REQUEST: i32 = -32600;
pub const METHOD_NOT_FOUND: i32 = -32601;
pub const INVALID_PARAMS: i32 = -32602;

/// What a tool hands back: text either way, `Err` marked as the tool's own failure.
pub type ToolResult = Result<String, String>;

/// A request that never reached a tool.
pub struct CallError(pub String);

pub trait Server: Clone + Send + Sync + 'static {
    const NAME: &'static str;
    const VERSION: &'static str;
    fn tools() -> Vec<Value>;
    fn call(&self, name: &str, arguments: Value) -> impl Future<Output = Result<ToolResult, CallError>> + Send;
}

/// A tool argument type: its JSON schema.
pub trait Param {
    const REQUIRED: bool = true;
    fn schema() -> Value;
}

impl Param for String {
    fn schema() -> Value {
        json!({ "type": "string" })
    }
}

impl Param for bool {
    fn schema() -> Value {
        json!({ "type": "boolean" })
    }
}

impl Param for u64 {
    fn schema() -> Value {
        json!({ "type": "integer", "minimum": 0 })
    }
}

impl Param for usize {
    fn schema() -> Value {
        u64::schema()
    }
}

impl<T: Param> Param for Option<T> {
    const REQUIRED: bool = false;
    fn schema() -> Value {
        let mut schema = T::schema();
        schema["type"] = json!([schema["type"], "null"]);
        schema
    }
}

/// Declares argument structs, each field with the description a model reads. `= default` makes a
/// field optional and is what the schema advertises.
macro_rules! params {
    ($($request:ident { $($field:ident: $kind:ty => $about:literal $(= $default:expr)?),+ $(,)? })+) => {$(
        #[derive(Debug)]
        pub struct $request {
            $(pub $field: $kind,)+
        }

        impl $request {
            pub fn schema() -> serde_json::Value {
                let mut properties = serde_json::Map::new();
                let mut required: Vec<&str> = Vec::new();
                $({
                    let mut schema = <$kind as $crate::mcp::Param>::schema();
                    schema["description"] = serde_json::Value::from($about);
                    #[allow(unused_mut, unused_assignments)]
                    let mut defaulted = false;
                    $(
                        let value: $kind = $default;
                        schema["default"] = serde_json::json!(value);
                        defaulted = true;
                    )?
                    if !defaulted && <$kind as $crate::mcp::Param>::REQUIRED {
                        required.push(stringify!($field));
                    }
                    properties.insert(stringify!($field).into(), schema);
                })+
                let mut schema = serde_json::json!({ "type": "object", "properties": properties });
                if !required.is_empty() {
                    schema["required"] = serde_json::json!(required);
                }
                schema
            }

            pub fn parse(mut arguments: serde_json::Map<String, serde_json::Value>) -> Result<Self, $crate::mcp::CallError> {
                Ok(Self {
                    $($field: match arguments.remove(stringify!($field)) {
                        Some(value) => serde_json::from_value(value).map_err(|e| {
                            $crate::mcp::CallError(format!("invalid `{}`: {e}", stringify!($field)))
                        })?,
                        None => $crate::mcp::params!(@absent $field $(, $default)?),
                    },)+
                })
            }
        }
    )+};
    (@absent $field:ident, $default:expr) => { $default };
    // An `Option` reads as none; anything else is missing.
    (@absent $field:ident) => {
        serde_json::from_value(serde_json::Value::Null)
            .map_err(|_| $crate::mcp::CallError(format!("missing `{}`", stringify!($field))))?
    };
}
pub(crate) use params;

/// Ties each method of `$server` to its name, description and arguments.
macro_rules! tools {
    ($server:ty, $version:expr, $name:literal; $($tool:ident $(($request:ty))? => $about:literal,)+) => {
        impl $crate::mcp::Server for $server {
            const NAME: &'static str = $name;
            const VERSION: &'static str = $version;

            fn tools() -> Vec<serde_json::Value> {
                vec![$(serde_json::json!({
                    "name": stringify!($tool),
                    "description": $about,
                    "inputSchema": $crate::mcp::tools!(@schema $($request)?),
                })),+]
            }

            async fn call(
                &self,
                name: &str,
                arguments: serde_json::Value,
            ) -> Result<$crate::mcp::ToolResult, $crate::mcp::CallError> {
                let arguments = match arguments {
                    serde_json::Value::Object(map) => map,
                    serde_json::Value::Null => Default::default(),
                    _ => return Err($crate::mcp::CallError("arguments must be an object".into())),
                };
                $(if name == stringify!($tool) {
                    return Ok($crate::mcp::tools!(@run self, arguments, $tool $(, $request)?));
                })+
                Err($crate::mcp::CallError(format!("tool not found: {name}")))
            }
        }
    };
    (@schema $request:ty) => { <$request>::schema() };
    (@schema) => { serde_json::json!({ "type": "object", "properties": {} }) };
    (@run $self:ident, $arguments:ident, $tool:ident, $request:ty) => {
        $self.$tool(<$request>::parse($arguments)?).await
    };
    (@run $self:ident, $arguments:ident, $tool:ident) => {{
        drop($arguments);
        $self.$tool().await
    }};
}
pub(crate) use tools;

fn reply(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn fail(id: &Value, code: i32, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

fn initialized<S: Server>(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or_default();
    let version = VERSIONS.iter().find(|v| **v == asked).unwrap_or(&VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": S::NAME, "version": S::VERSION },
    })
}

/// The next line without its newline; `None` at the end of input.
async fn next_line(input: &mut (impl AsyncBufRead + Unpin)) -> std::io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    let n = input.take(LINE_CAP + 1).read_until(b'\n', &mut line).await?;
    if n == 0 {
        return Ok(None);
    }
    if line.len() as u64 > LINE_CAP && !line.ends_with(b"\n") {
        return Err(std::io::Error::other("message too long"));
    }
    Ok(Some(line))
}

/// Answer `input` on `output` until it closes. Calls run side by side, so a waiting one holds up
/// no other.
pub async fn serve<S: Server>(
    server: S,
    input: impl AsyncRead + Unpin,
    mut output: impl AsyncWrite + Unpin + Send + 'static,
) -> std::io::Result<()> {
    let (send, mut outgoing) = mpsc::unbounded_channel::<Value>();
    // spawn-detached: writes finished replies out; it reads no account state.
    let writer = tokio::spawn(async move {
        while let Some(message) = outgoing.recv().await {
            let mut line = serde_json::to_vec(&message).unwrap_or_default();
            line.push(b'\n');
            output.write_all(&line).await?;
            output.flush().await?;
        }
        Ok::<_, std::io::Error>(())
    });

    let mut input = BufReader::new(input);
    let mut calls = JoinSet::new();
    let running: Arc<Mutex<HashMap<String, AbortHandle>>> = Arc::default();
    while let Some(line) = next_line(&mut input).await? {
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        while calls.try_join_next().is_some() {}
        let Ok(mut message) = serde_json::from_slice::<Value>(&line) else {
            let _ = send.send(fail(&Value::Null, PARSE_ERROR, "not JSON"));
            continue;
        };
        let id = message.get("id").cloned();
        let params = message.get_mut("params").map(Value::take).unwrap_or(Value::Null);
        let Some(method) = message["method"].as_str() else {
            // A response to something we never asked has nothing to answer.
            if message.get("result").is_none() && message.get("error").is_none() {
                let _ = send.send(fail(&id.unwrap_or(Value::Null), INVALID_REQUEST, "no method"));
            }
            continue;
        };
        let Some(id) = id else {
            if method == "notifications/cancelled" {
                let key = params["requestId"].to_string();
                if let Some(call) = running.lock().expect("never poisoned").remove(&key) {
                    call.abort();
                }
            }
            continue;
        };
        let answer = match method {
            "initialize" => reply(&id, initialized::<S>(&params)),
            "ping" => reply(&id, json!({})),
            "tools/list" => reply(&id, json!({ "tools": S::tools() })),
            "tools/call" => {
                let Value::Object(mut params) = params else {
                    let _ = send.send(fail(&id, INVALID_PARAMS, "no tool named"));
                    continue;
                };
                let name = params.remove("name").and_then(|n| n.as_str().map(str::to_string)).unwrap_or_default();
                let arguments = params.remove("arguments").unwrap_or(Value::Null);
                let (server, send, key) = (server.clone(), send.clone(), id.to_string());
                let (done, held) = (running.clone(), key.clone());
                let mut map = running.lock().expect("never poisoned");
                // spawn-detached: a tool may swap accounts and has to see the new one after.
                let call = calls.spawn(async move {
                    let answer = match server.call(&name, arguments).await {
                        Ok(result) => {
                            let failed = result.is_err();
                            let text = result.unwrap_or_else(|e| e);
                            reply(&id, json!({ "content": [{ "type": "text", "text": text }], "isError": failed }))
                        }
                        Err(CallError(why)) => fail(&id, INVALID_PARAMS, why),
                    };
                    done.lock().expect("never poisoned").remove(&held);
                    let _ = send.send(answer);
                });
                map.insert(key, call);
                continue;
            }
            _ => fail(&id, METHOD_NOT_FOUND, "method not found"),
        };
        let _ = send.send(answer);
    }

    let _ = tokio::time::timeout(DRAIN, async { while calls.join_next().await.is_some() {} }).await;
    calls.abort_all();
    drop(send);
    writer.await.map_err(std::io::Error::other)?
}

#[cfg(test)]
mod tests {
    use super::*;

    params! {
        Echo {
            text: String => "What to say",
            times: usize => "How often" = 2,
            end: Option<String> => "Appended",
        }
    }

    #[derive(Clone)]
    struct Parrot;

    impl Parrot {
        async fn echo(&self, req: Echo) -> ToolResult {
            Ok(req.text.repeat(req.times) + req.end.as_deref().unwrap_or(""))
        }

        async fn wait(&self) -> ToolResult {
            std::future::pending().await
        }

        async fn refuse(&self) -> ToolResult {
            Err("no".into())
        }
    }

    tools! { Parrot, "1.0", "parrot";
        echo(Echo) => "Say it back",
        wait => "Never answers",
        refuse => "Always fails",
    }

    /// Every reply to `lines`, by id (parse errors under "null").
    async fn talk(lines: &[&str]) -> HashMap<String, Value> {
        let input = lines.join("\n");
        let (client, server) = tokio::io::duplex(1 << 20);
        serve(Parrot, input.as_bytes(), server).await.unwrap();
        let mut replies = HashMap::new();
        let mut out = BufReader::new(client);
        while let Some(line) = next_line(&mut out).await.unwrap() {
            let v: Value = serde_json::from_slice(&line).unwrap();
            replies.insert(v["id"].to_string(), v);
        }
        replies
    }

    fn call(id: u32, name: &str, arguments: &str) -> String {
        format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#)
    }

    #[tokio::test]
    async fn the_handshake_lists_the_tools() {
        let r = talk(&[
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"ping"}"#,
            r#"{"jsonrpc":"2.0","id":5,"method":"resources/list"}"#,
            "{nonsense",
        ])
        .await;
        assert_eq!(r.len(), 6, "the notification is not answered");
        assert_eq!(r["1"]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r["1"]["result"]["serverInfo"]["name"], "parrot");
        assert_eq!(r["3"]["result"]["protocolVersion"], VERSIONS[0]);
        assert_eq!(r["4"]["result"], json!({}));
        assert_eq!(r["5"]["error"]["code"], METHOD_NOT_FOUND);
        assert_eq!(r["null"]["error"]["code"], PARSE_ERROR);
        let schema = &r["2"]["result"]["tools"][0]["inputSchema"];
        assert_eq!(schema["required"], json!(["text"]));
        assert_eq!(schema["properties"]["times"]["default"], 2);
        assert_eq!(schema["properties"]["end"]["type"], json!(["string", "null"]));
    }

    #[tokio::test]
    async fn calls_answer_and_bad_ones_say_why() {
        let lines = [
            call(1, "echo", r#"{"text":"a"}"#),
            call(2, "echo", r#"{"text":"a","times":3,"end":"!"}"#),
            call(3, "echo", "{}"),
            call(4, "echo", r#"{"text":5}"#),
            call(5, "nothing", "{}"),
            call(6, "refuse", "{}"),
        ];
        let r = talk(&lines.iter().map(String::as_str).collect::<Vec<_>>()).await;
        assert_eq!(r["1"]["result"]["content"][0]["text"], "aa");
        assert_eq!(r["2"]["result"]["content"][0]["text"], "aaa!");
        for id in ["3", "4", "5"] {
            assert_eq!(r[id]["error"]["code"], INVALID_PARAMS, "{id}");
        }
        assert_eq!(r["6"]["result"]["isError"], true);
    }

    #[tokio::test]
    async fn a_cancelled_call_is_dropped_and_holds_up_no_other() {
        let r = talk(&[
            &call(1, "wait", "{}"),
            &call(2, "echo", r#"{"text":"b"}"#),
            r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":1}}"#,
        ])
        .await;
        assert_eq!(r.len(), 1);
        assert!(r.contains_key("2"));
    }
}

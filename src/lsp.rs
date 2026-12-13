//! Full document synchronization; never execute tapes or resolve external files.
use anyhow::{Context, Result, ensure};
use k7::{
    settings::{KEYS, Settings},
    tape::{Command, Tape},
};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

pub(super) fn diagnostics(text: &str) -> Vec<Value> {
    let check = || -> Result<()> {
        let mut settings = Settings::default();
        for (line, cmd) in Tape::parse_document(text)?.commands {
            if let Command::Set(key, value) = cmd {
                settings
                    .apply(&key, &value)
                    .with_context(|| format!("line {line}"))?;
            }
        }
        Ok(())
    };
    let Err(error) = check() else { return vec![] };
    let message = format!("{error:#}");
    let line = message
        .strip_prefix("line ")
        .and_then(|s| s.split(':').next()?.parse::<usize>().ok())
        .unwrap_or(1)
        .saturating_sub(1);
    let end = text
        .lines()
        .nth(line)
        .unwrap_or_default()
        .encode_utf16()
        .count();
    vec![
        json!({"range":{"start":{"line":line,"character":0},"end":{"line":line,"character":end}},"severity":1,"source":"k7","message":message}),
    ]
}

fn receive(input: &mut impl BufRead) -> Result<Option<Value>> {
    let mut size = None;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header)? == 0 {
            return Ok(None);
        }
        if header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("Content-Length")
        {
            size = Some(value.trim().parse::<usize>()?);
        }
    }
    let size = size.context("missing Content-Length")?;
    ensure!(size <= 16 * 1024 * 1024, "message exceeds 16 MiB");
    let mut data = vec![0; size];
    input.read_exact(&mut data)?;
    Ok(Some(serde_json::from_slice(&data)?))
}

pub fn serve() -> Result<()> {
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    while let Some(msg) = receive(&mut input)? {
        let params = &msg["params"];
        let doc = &params["textDocument"];
        let id = &msg["id"];
        let response=match msg["method"].as_str().unwrap_or_default(){
            "initialize"=>json!({"jsonrpc":"2.0","id":id,"result":{"capabilities":{"textDocumentSync":1,"completionProvider":{}}}}),
            "exit"=>break,
            "shutdown"=>json!({"jsonrpc":"2.0","id":id,"result":null}),
            "textDocument/completion"=>{
                let items:Vec<_>=KEYS.iter().map(|(label,detail)|json!({"label":label,"detail":detail,"kind":10})).collect();
                json!({"jsonrpc":"2.0","id":id,"result":items})
            }
            "textDocument/didOpen"|"textDocument/didChange"|"textDocument/didClose"=>{
                let text=doc["text"].as_str().or_else(||params["contentChanges"][0]["text"].as_str()).unwrap_or_default();
                json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":doc["uri"],"diagnostics":diagnostics(text)}})
            }
            _ if id.is_null()=>continue,
            _=>json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
        }.to_string();
        write!(
            output,
            "Content-Length: {}\r\n\r\n{response}",
            response.len()
        )?;
        output.flush()?;
    }
    Ok(())
}

#[test]
fn editor_does_not_resolve_sources() {
    for cmd in ["Source", "Source@10ms"] {
        let d = diagnostics(&format!("{cmd} missing.tape\nSet Framerate 0"));
        assert_eq!(d[0]["range"]["start"]["line"], 1);
    }
}

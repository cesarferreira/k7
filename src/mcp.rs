//! Stdio tools with no tape execution or client-selected filesystem paths.
use super::{Renderer, preview, runner, settings, still, theme};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    path::Path,
};

type Session = (runner::Recording, settings::Settings);

fn tools(recording: bool) -> Value {
    let mut list = Vec::new();
    for (name, description, style) in [
        ("list_themes", "List terminal themes", false),
        ("list_presets", "List visual presets", false),
        ("preview_style", "Render sample content as PNG", true),
        (
            "inspect_recording",
            "Inspect the preselected recording",
            false,
        ),
        (
            "export_recording",
            "Render the preselected recording as SVG text",
            true,
        ),
    ] {
        if !recording && name.ends_with("_recording") {
            continue;
        }
        let schema = if style {
            json!({"type":"object","properties":{"preset":{"type":"string","enum":settings::PRESETS.iter().map(|p|p.0).collect::<Vec<_>>() }},"required":["preset"],"additionalProperties":false})
        } else {
            json!({"type":"object","properties":{},"additionalProperties":false})
        };
        list.push(json!({"name":name,"description":description,"inputSchema":schema}));
    }
    json!({"tools":list})
}

fn call(params: &Value, session: Option<&Session>) -> Result<Value> {
    let mut s = session.map(|(_, s)| s.clone()).unwrap_or_default();
    let text=match params["name"].as_str().unwrap_or_default(){
        "list_themes"=>theme::names().collect::<Vec<_>>().join("\n"),
        "list_presets"=>settings::PRESETS.iter().map(|p|p.0).collect::<Vec<_>>().join("\n"),
        "inspect_recording" if session.is_some()=>json!({"frames":session.unwrap().0.frames.len(),"fps":s.framerate,"columns":s.columns,"rows":s.rows}).to_string(),
        name @ ("preview_style"|"export_recording")=>{
            s.apply("Preset",params["arguments"]["preset"].as_str().unwrap_or_default())?;
            if name=="preview_style" {
                let png=still(&s,Path::new("."))?.encode_png()?;
                return Ok(json!({"content":[{"type":"image","mimeType":"image/png","data":preview::base64_encode(&png)}]}));
            }
            let Some((rec,_))=session else {bail!("no recording selected")};
            let renderer=Renderer::new(&s,Path::new("."))?;
            k7::svg::render_svg(rec,&renderer,&s)
        }
        _=>bail!("unknown tool"),
    };
    Ok(json!({"content":[{"type":"text","text":text}]}))
}

fn reply(request: Value, session: Option<&Session>) -> Option<Value> {
    let id = request.get("id")?;
    let result = match request["method"].as_str()? {
        "initialize" => {
            json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"k7","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => tools(session.is_some()),
        "tools/call" => call(&request["params"], session).unwrap_or_else(
            |e| json!({"isError":true,"content":[{"type":"text","text":e.to_string()}]}),
        ),
        _ => {
            return Some(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
            );
        }
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

pub fn serve(path: Option<&Path>) -> Result<()> {
    let session = path.map(k7::archive::load).transpose()?;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let response = match serde_json::from_str(&line?) {
            Ok(request) => reply(request, session.as_ref()),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(data) = response {
            writeln!(out, "{data}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tools_require_explicit_recording() {
        assert_eq!(tools(false)["tools"].as_array().unwrap().len(), 3);
        assert_eq!(tools(true)["tools"].as_array().unwrap().len(), 5);
        assert!(
            call(
                &json!({"name":"export_recording","arguments":{"preset":"apple","path":"demo.k7"}}),
                None
            )
            .is_err()
        );
        assert!(reply(json!({"method":"notifications/initialized"}), None).is_none());
    }
}

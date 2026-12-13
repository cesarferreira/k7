//! Clients cannot select files or execute commands. Only the host can preload a tape.
use super::{Renderer, preview, runner, settings, still, theme};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    path::Path,
};

type Session = (runner::Recording, settings::Settings);

fn tools(recording: bool, tape: bool) -> Value {
    let mut list = vec![
        json!({"name":"validate_tape","description":"Check tape text without resolving Source or executing commands","inputSchema":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"],"additionalProperties":false}}),
    ];
    for (name, description, style) in [
        (
            "render_tape",
            "Return the cached SVG of the host-selected tape",
            false,
        ),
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
        if (!recording && name.ends_with("_recording")) || (!tape && name == "render_tape") {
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

fn call(params: &Value, session: Option<&Session>, svg: Option<&str>) -> Result<Value> {
    let mut s = session.map(|(_, s)| s.clone()).unwrap_or_default();
    let text=match params["name"].as_str().unwrap_or_default(){
        "validate_tape"=>{
            let Some(text)=params["arguments"]["text"].as_str() else {bail!("expected tape text")};
            let diagnostics=super::lsp::diagnostics(text);
            json!({"valid":diagnostics.is_empty(),"diagnostics":diagnostics}).to_string()
        }
        "render_tape"=>{
            if params["arguments"].as_object().is_some_and(|a|!a.is_empty()) { bail!("render_tape takes no arguments") }
            let Some(svg)=svg else { bail!("no tape selected") };
            svg.to_owned()
        }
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

fn reply(request: Value, session: Option<&Session>, svg: Option<&str>) -> Option<Value> {
    let id = request.get("id")?;
    let result = match request["method"].as_str()? {
        "initialize" => {
            json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"k7","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => tools(session.is_some(), svg.is_some()),
        "tools/call" => call(&request["params"], session, svg).unwrap_or_else(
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

fn preload(path: &Path) -> Result<String> {
    let tape = super::Tape::load(path)?;
    if tape
        .commands
        .iter()
        .any(|(_, cmd)| matches!(cmd, super::Command::Screenshot(_)))
    {
        bail!("MCP does not support Screenshot");
    }
    let base = path.parent().unwrap_or(Path::new("."));
    let s = k7::build_settings(&tape, &[], base)?;
    let mut renderer = Renderer::new(&s, base)?;
    let rec = runner::run(&tape, &s, &mut renderer, &|_| {})?;
    Ok(k7::svg::render_svg(&rec, &renderer, &s))
}

pub fn serve(path: Option<&Path>, trusted_tape: Option<&Path>) -> Result<()> {
    let svg = trusted_tape.map(preload).transpose()?;
    let session = path.map(k7::archive::load).transpose()?;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let response = match serde_json::from_str(&line?) {
            Ok(request) => reply(request, session.as_ref(), svg.as_deref()),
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
        assert_eq!(tools(false, false)["tools"].as_array().unwrap().len(), 4);
        assert_eq!(tools(true, true)["tools"].as_array().unwrap().len(), 7);
        assert!(
            call(
                &json!({"name":"export_recording","arguments":{"preset":"apple","path":"demo.k7"}}),
                None,
                None
            )
            .is_err()
        );
        assert!(reply(json!({"method":"notifications/initialized"}), None, None).is_none());
        let request = json!({"name":"render_tape"});
        assert!(call(&request, None, None).is_err());
        assert_eq!(
            call(&request, None, Some("cached")).unwrap()["content"][0]["text"],
            "cached"
        );
        assert!(
            call(
                &json!({"name":"render_tape","arguments":{"path":"other"}}),
                None,
                Some("cached")
            )
            .is_err()
        );
    }
}

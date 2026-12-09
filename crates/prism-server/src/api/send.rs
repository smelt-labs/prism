use crate::state::{AppState, WsEvent};
use axum::{
    extract::State,
    http::{header::CONTENT_TYPE, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use prism_core::detect::{compute_session_id, compute_visit_id, detect_client, is_bot};
use prism_core::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;
use uuid::Uuid;

const TRACKER_JS: &str = r#"(function(){
  var s=document.currentScript;if(!s)return;
  var wid=s.getAttribute('data-website-id');if(!wid)return;
  var host=s.getAttribute('data-host-url')||(new URL(s.src)).origin;
  var ep=host.replace(/\/$/,'')+'/api/send';
  var cache='';
  function send(type,extra){
    var p=Object.assign({website:wid,url:location.pathname+location.search,referrer:document.referrer,title:document.title,hostname:location.hostname,screen:screen.width+'x'+screen.height,language:navigator.language},extra||{});
    fetch(ep,{method:'POST',headers:{'Content-Type':'application/json','x-prism-cache':cache},body:JSON.stringify({type:type,payload:p}),keepalive:true})
      .then(function(r){return r.json();})
      .then(function(d){if(d&&d.cache)cache=d.cache;})
      .catch(function(){});
  }
  function track(name,data){
    if(typeof name==='string')send('event',{name:name,data:data});
    else send('event',name);
  }
  function identify(id,data){send('identify',{id:id,data:data});}
  window.prism={track:track,identify:identify};
  window.umami=window.prism;
  if(s.getAttribute('data-auto-track')!=='false'){
    send('event');
    var push=history.pushState;
    history.pushState=function(){push.apply(history,arguments);send('event');};
    window.addEventListener('popstate',function(){send('event');});
    document.addEventListener('click',function(e){
      var el=e.target&&e.target.closest?e.target.closest('[data-prism-event],[data-umami-event]'):null;
      if(!el)return;
      var ev=el.getAttribute('data-prism-event')||el.getAttribute('data-umami-event');
      if(ev)track(ev);
    },true);
  }
})();"#;

pub async fn tracker_script() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(CONTENT_TYPE, "application/javascript; charset=utf-8")],
        TRACKER_JS,
    )
}

#[derive(Deserialize)]
pub struct SendBody {
    #[serde(rename = "type")]
    pub event_type: String,
    pub payload: SendPayload,
}

#[derive(Deserialize)]
pub struct SendPayload {
    pub website: Uuid,
    pub url: Option<String>,
    pub referrer: Option<String>,
    pub title: Option<String>,
    pub hostname: Option<String>,
    pub screen: Option<String>,
    pub language: Option<String>,
    pub name: Option<String>,
    pub tag: Option<String>,
    pub id: Option<String>,
    pub data: Option<Value>,
    pub lcp: Option<f64>,
    pub inp: Option<f64>,
    pub cls: Option<f64>,
    pub fcp: Option<f64>,
    pub ttfb: Option<f64>,
}

pub async fn ingest_event(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(body): Json<SendBody>,
) -> AppResult<Json<Value>> {
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if is_bot(ua) {
        return Ok(Json(json!({ "beep": "boop" })));
    }

    let payload = body.payload;

    // Verify website exists
    let domain: Option<String> = sqlx::query_scalar(
        "SELECT domain FROM websites WHERE website_id = $1 AND deleted_at IS NULL",
    )
    .bind(payload.website)
    .fetch_optional(&state.db)
    .await?;

    let Some(website_domain) = domain else {
        return Err(AppError::NotFound("Website not found".to_string()));
    };

    let ip = headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .unwrap_or("0.0.0.0")
        .trim();

    let country = headers
        .get("cf-ipcountry")
        .or_else(|| headers.get("x-vercel-ip-country"))
        .or_else(|| headers.get("cloudfront-viewer-country"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(2).collect::<String>().to_uppercase());

    let region = headers
        .get("cf-region-code")
        .or_else(|| headers.get("x-vercel-ip-country-region"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let city = headers
        .get("cf-ipcity")
        .or_else(|| headers.get("x-vercel-ip-city"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let client = detect_client(ua, payload.screen.as_deref());
    let session_id = compute_session_id(
        payload.website,
        ip,
        ua,
        payload.id.as_deref(),
        &state.config.app_secret,
    );
    let visit_id = compute_visit_id(session_id);

    // Upsert session
    sqlx::query(
        "INSERT INTO sessions (
            session_id, website_id, browser, os, device, screen, language, country, region, city, distinct_id
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (session_id) DO NOTHING",
    )
    .bind(session_id)
    .bind(payload.website)
    .bind(&client.browser)
    .bind(&client.os)
    .bind(&client.device)
    .bind(&payload.screen)
    .bind(&payload.language)
    .bind(&country)
    .bind(&region)
    .bind(&city)
    .bind(&payload.id)
    .execute(&state.db)
    .await?;

    if body.event_type == "identify" {
        if let Some(Value::Object(map)) = payload.data {
            for (k, v) in map {
                let (str_v, num_v, dt) = extract_eav(&v);
                let _ = sqlx::query(
                    "INSERT INTO session_data (website_id, session_id, data_key, string_value, number_value, data_type)
                     VALUES ($1, $2, $3, $4, $5, $6)
                     ON CONFLICT (session_id, data_key) DO UPDATE SET
                        string_value = EXCLUDED.string_value,
                        number_value = EXCLUDED.number_value,
                        data_type = EXCLUDED.data_type",
                )
                .bind(payload.website)
                .bind(session_id)
                .bind(&k)
                .bind(&str_v)
                .bind(num_v)
                .bind(dt)
                .execute(&state.db)
                .await;
            }
        }
        return Ok(Json(json!({ "sessionId": session_id, "visitId": visit_id })));
    }

    // Parse URL & UTM params
    let raw_url = payload.url.as_deref().unwrap_or("/");
    let (url_path, url_query, utm_source, utm_medium, utm_campaign, utm_content, utm_term) =
        parse_url_parts(raw_url);

    // Parse referrer (omit self-referrals)
    let (ref_path, ref_query, ref_domain) =
        parse_referrer(payload.referrer.as_deref(), &website_domain);

    let event_type_num = if payload.name.is_some() { 2 } else { 1 };

    let event_id: Uuid = sqlx::query_scalar(
        "INSERT INTO website_events (
            website_id, session_id, visit_id, url_path, url_query, page_title, hostname,
            referrer_path, referrer_query, referrer_domain,
            utm_source, utm_medium, utm_campaign, utm_content, utm_term,
            event_type, event_name, tag, lcp, inp, cls, fcp, ttfb
         ) VALUES (
            $1, $2, $3, $4, $5, $6, $7,
            $8, $9, $10,
            $11, $12, $13, $14, $15,
            $16, $17, $18, $19, $20, $21, $22, $23
         ) RETURNING event_id",
    )
    .bind(payload.website)
    .bind(session_id)
    .bind(visit_id)
    .bind(&url_path)
    .bind(&url_query)
    .bind(&payload.title)
    .bind(&payload.hostname)
    .bind(&ref_path)
    .bind(&ref_query)
    .bind(&ref_domain)
    .bind(&utm_source)
    .bind(&utm_medium)
    .bind(&utm_campaign)
    .bind(&utm_content)
    .bind(&utm_term)
    .bind(event_type_num)
    .bind(&payload.name)
    .bind(&payload.tag)
    .bind(payload.lcp)
    .bind(payload.inp)
    .bind(payload.cls)
    .bind(payload.fcp)
    .bind(payload.ttfb)
    .fetch_one(&state.db)
    .await?;

    if let Some(Value::Object(map)) = payload.data {
        for (k, v) in map {
            let (str_v, num_v, dt) = extract_eav(&v);
            let _ = sqlx::query(
                "INSERT INTO event_data (website_id, website_event_id, data_key, string_value, number_value, data_type)
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(payload.website)
            .bind(event_id)
            .bind(&k)
            .bind(&str_v)
            .bind(num_v)
            .bind(dt)
            .execute(&state.db)
            .await;
        }
    }

    let _ = state.tx.send(WsEvent::EventIngested {
        website_id: payload.website,
        url_path,
        event_type: event_type_num,
        event_name: payload.name,
        country,
    });

    Ok(Json(json!({
        "cache": format!("{}:{}", session_id, visit_id),
        "sessionId": session_id,
        "visitId": visit_id,
    })))
}

fn parse_url_parts(
    raw: &str,
) -> (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    let full = if raw.starts_with("http") {
        raw.to_string()
    } else {
        format!("https://placeholder.local{}", if raw.starts_with('/') { raw.to_string() } else { format!("/{}", raw) })
    };

    let Ok(parsed) = Url::parse(&full) else {
        return (raw.to_string(), None, None, None, None, None, None);
    };

    let path = parsed.path().to_string();
    let query = parsed.query().map(|q| q.to_string());
    let mut utm_source = None;
    let mut utm_medium = None;
    let mut utm_campaign = None;
    let mut utm_content = None;
    let mut utm_term = None;

    for (k, v) in parsed.query_pairs() {
        match k.as_ref() {
            "utm_source" => utm_source = Some(v.into_owned()),
            "utm_medium" => utm_medium = Some(v.into_owned()),
            "utm_campaign" => utm_campaign = Some(v.into_owned()),
            "utm_content" => utm_content = Some(v.into_owned()),
            "utm_term" => utm_term = Some(v.into_owned()),
            _ => {}
        }
    }

    (path, query, utm_source, utm_medium, utm_campaign, utm_content, utm_term)
}

fn parse_referrer(
    raw_ref: Option<&str>,
    website_domain: &str,
) -> (Option<String>, Option<String>, Option<String>) {
    let Some(r) = raw_ref else {
        return (None, None, None);
    };
    if r.is_empty() {
        return (None, None, None);
    }
    let Ok(parsed) = Url::parse(r) else {
        return (None, None, None);
    };
    let host = parsed.host_str().unwrap_or("");
    if host.is_empty() || host == website_domain {
        return (None, None, None);
    }
    (
        Some(parsed.path().to_string()),
        parsed.query().map(|q| q.to_string()),
        Some(host.to_string()),
    )
}

fn extract_eav(v: &Value) -> (Option<String>, Option<f64>, i32) {
    match v {
        Value::String(s) => (Some(s.clone()), None, 1),
        Value::Number(n) => (Some(n.to_string()), n.as_f64(), 2),
        Value::Bool(b) => (Some(b.to_string()), None, 3),
        other => (Some(other.to_string()), None, 1),
    }
}

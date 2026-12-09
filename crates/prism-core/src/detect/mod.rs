use chrono::{Datelike, Timelike, Utc};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ClientInfo {
    pub browser: String,
    pub os: String,
    pub device: String,
}

pub fn is_bot(user_agent: &str) -> bool {
    let ua = user_agent.to_lowercase();
    const BOT_TOKENS: &[&str] = &[
        "bot",
        "crawler",
        "spider",
        "slurp",
        "bingpreview",
        "headlesschrome",
        "lighthouse",
        "pingdom",
        "uptimerobot",
        "curl/",
        "wget/",
        "python-requests",
        "go-http-client",
    ];
    BOT_TOKENS.iter().any(|t| ua.contains(t))
}

pub fn detect_client(user_agent: &str, screen: Option<&str>) -> ClientInfo {
    let ua = user_agent.to_lowercase();

    let browser = if ua.contains("edg/") || ua.contains("edge/") {
        "edge"
    } else if ua.contains("opr/") || ua.contains("opera") {
        "opera"
    } else if ua.contains("chrome/") && !ua.contains("chromium") {
        "chrome"
    } else if ua.contains("firefox/") {
        "firefox"
    } else if ua.contains("safari/") && !ua.contains("chrome") {
        "safari"
    } else if ua.contains("chromium") {
        "chromium"
    } else {
        "unknown"
    };

    let os = if ua.contains("windows") {
        "Windows"
    } else if ua.contains("iphone") || ua.contains("ipad") || ua.contains("ios") {
        "iOS"
    } else if ua.contains("mac os x") || ua.contains("macintosh") {
        "Mac OS"
    } else if ua.contains("android") {
        "Android"
    } else if ua.contains("linux") {
        "Linux"
    } else {
        "unknown"
    };

    let device = if ua.contains("ipad") || ua.contains("tablet") {
        "tablet"
    } else if ua.contains("mobile") || ua.contains("iphone") || (ua.contains("android") && !ua.contains("tablet")) {
        "mobile"
    } else if let Some(scr) = screen {
        let width = scr
            .split('x')
            .next()
            .and_then(|w| w.parse::<u32>().ok())
            .unwrap_or(1920);
        if width <= 1920 {
            "laptop"
        } else {
            "desktop"
        }
    } else {
        "desktop"
    };

    ClientInfo {
        browser: browser.to_string(),
        os: os.to_string(),
        device: device.to_string(),
    }
}

/// Generates a privacy-preserving deterministic session UUIDv5 using a monthly rotating salt.
pub fn compute_session_id(
    website_id: Uuid,
    ip: &str,
    user_agent: &str,
    distinct_id: Option<&str>,
    app_secret: &str,
) -> Uuid {
    let now = Utc::now();
    let monthly_salt = format!("{}-{:02}", now.year(), now.month());
    let input = format!(
        "{}|{}|{}|{}|{}|{}",
        website_id,
        ip,
        user_agent,
        monthly_salt,
        distinct_id.unwrap_or(""),
        app_secret
    );
    let digest = Sha256::digest(input.as_bytes());
    let hex_hash: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    Uuid::new_v5(&Uuid::NAMESPACE_OID, hex_hash.as_bytes())
}

/// Generates an hourly visit UUIDv5 from session_id.
pub fn compute_visit_id(session_id: Uuid) -> Uuid {
    let now = Utc::now();
    let hour_bucket = format!(
        "{}-{:02}-{:02}T{:02}",
        now.year(),
        now.month(),
        now.day(),
        now.hour()
    );
    Uuid::new_v5(&session_id, hour_bucket.as_bytes())
}

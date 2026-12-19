use clap::Parser;
use std::env;

#[derive(Parser, Debug)]
#[command(about = "RDP client")]
struct Args {
    /// Swap Alt and Meta (Super/GUI) keys
    #[arg(long, default_value_t = false)]
    swap_alt_meta: bool,
    /// Disable AVC444/AVC444v2 and use AVC420 only
    #[arg(long, default_value_t = false)]
    disable_avc444: bool,
}

#[derive(Debug, Clone)]
pub struct RdpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub domain: String,
    pub width: u16,
    pub height: u16,
    pub swap_alt_meta: bool,
    pub disable_avc444: bool,
}

impl RdpConfig {
    pub fn from_env_and_args() -> Result<Self, Box<dyn std::error::Error>> {
        let args = Args::parse();
        let host = env::var("RDP_HOST")?;
        let port = env::var("RDP_PORT")?.parse::<u16>()?;
        let username = env::var("RDP_USER")?;
        let password = env::var("RDP_PASSWORD")?;
        let domain = env::var("RDP_DOMAIN").unwrap_or_default();

        let window_size = env::var("RDP_WINDOW_SIZE").unwrap_or_else(|_| "1280x800".to_string());
        let (width, height) = parse_window_size(&window_size)?;

        let swap_alt_meta = args.swap_alt_meta
            || env::var("RDP_SWAP_ALT_META")
                .map(|v| v.to_lowercase() == "true" || v == "1")
                .unwrap_or(false);

        let disable_avc444 = args.disable_avc444;

        Ok(RdpConfig {
            host,
            port,
            username,
            password,
            domain,
            width,
            height,
            swap_alt_meta,
            disable_avc444,
        })
    }
}

fn parse_window_size(size: &str) -> Result<(u16, u16), Box<dyn std::error::Error>> {
    let trimmed = size.trim();
    let (width, height) = trimmed
        .split_once('x')
        .ok_or("Window size must be in WxH format (e.g., 1920x1080)")?;
    if width.is_empty() || height.is_empty() || height.contains('x') {
        return Err("Window size must be in WxH format (e.g., 1280x800)".into());
    }
    let width = width.parse::<u16>()?;
    let height = height.parse::<u16>()?;
    if width == 0 || height == 0 {
        return Err("Window width and height must be positive".into());
    }
    Ok((width, height))
}

#[cfg(test)]
mod tests {
    use super::parse_window_size;

    #[test]
    fn parses_window_size() {
        assert_eq!(parse_window_size("1920x1080").unwrap(), (1920, 1080));
    }

    #[test]
    fn rejects_invalid_window_size() {
        assert!(parse_window_size("1920x0").is_err());
        assert!(parse_window_size("1920").is_err());
        assert!(parse_window_size("1920xx1080").is_err());
    }
}

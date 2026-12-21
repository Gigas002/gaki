//! Open a URL in the default browser via the XDG desktop portal
//! (`org.freedesktop.portal.OpenURI`). Call from a worker: the portal call
//! waits for the desktop response.
use crate::utils::error::TuiError;

/// Open `url` in the default browser; refuses anything but a web address.
pub fn open(url: &str) -> Result<(), TuiError> {
    if !gaki_core::core::steam_urls::is_web_url(url) {
        return Err(TuiError::Problem(format!("not a web address: {url}")));
    }
    let uri =
        ashpd::Uri::parse(url).map_err(|e| TuiError::Problem(format!("invalid URL {url}: {e}")))?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        ashpd::desktop::open_uri::OpenFileRequest::default()
            .send_uri(&uri)
            .await?
            .response()
    })
    .map_err(|e| TuiError::Problem(format!("XDG portal OpenURI failed: {e}")))?;
    Ok(())
}

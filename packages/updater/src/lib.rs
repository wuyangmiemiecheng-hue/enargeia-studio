//! Metadata checks for public GitHub releases, or an explicitly configured
//! signed source. Only the latter may download and install updates.
//! The signed endpoint and key are fixed at build time. No JS capabilities required.
mod github;
pub use github::release_page;

use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use reqwest::{redirect::Policy, Url};
use serde_json::{json, Value};
use std::time::Duration;
use tauri::{plugin::TauriPlugin, AppHandle, Runtime};
use tauri_plugin_updater::{Config, Update, UpdaterExt};

const ENDPOINT: Option<&str> = option_env!("WB_UPDATE_ENDPOINT");
const PUBLIC_KEY: Option<&str> = option_env!("WB_UPDATE_PUBKEY");

pub fn plugin<R: Runtime>() -> TauriPlugin<R, Config> {
    tauri_plugin_updater::Builder::new()
        .default_version_comparator(|installed, release| release.version > installed)
        .build()
}

struct Source {
    endpoint: Url,
    key: String,
    #[cfg(test)]
    local_ca: Option<reqwest::Certificate>,
}

fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}

fn decode(text: &str) -> Result<String, String> {
    String::from_utf8(
        STANDARD
            .decode(text.trim())
            .map_err(|_| "Invalid update key or signature")?,
    )
    .map_err(|_| "Invalid signature encoding".into())
}

fn source(endpoint: Option<&str>, key: Option<&str>) -> Result<Option<Source>, String> {
    let url = endpoint.unwrap_or_default().trim();
    let key = key.unwrap_or_default().trim();
    if url.is_empty() && key.is_empty() {
        return Ok(None);
    }
    let endpoint = Url::parse(url).map_err(|_| "Missing or invalid update endpoint")?;
    if !allowed(&endpoint) {
        return Err("Expected a trusted HTTPS update source".into());
    }
    PublicKey::decode(&decode(key)?).map_err(|_| "Missing or invalid update public key")?;
    Ok(Some(Source {
        endpoint,
        key: key.to_string(),
        #[cfg(test)]
        local_ca: None,
    }))
}

impl Source {
    async fn query<R: Runtime>(&self, app: &AppHandle<R>) -> Result<Option<Update>, String> {
        #[cfg(test)]
        let ca = self.local_ca.clone();
        let updater = app
            .updater_builder()
            .pubkey(self.key.clone())
            .endpoints(vec![self.endpoint.clone()])
            .map_err(|_| "Invalid update endpoint")?
            .timeout(Duration::from_secs(90))
            .configure_client(move |client| {
                #[cfg(test)]
                let client = client.no_proxy();
                #[cfg(test)]
                let client = if let Some(cert) = ca.clone() {
                    client.add_root_certificate(cert)
                } else {
                    client
                };
                client.https_only(true).redirect(Policy::none())
            })
            .build()
            .map_err(|_| "Updater configuration failed")?;
        let update = updater
            .check()
            .await
            .map_err(|_| "Update check failed. Current version unchanged")?;
        if let Some(update) = &update {
            if !allowed(&update.download_url)
                || update.download_url.origin() != self.endpoint.origin()
            {
                return Err("Update must come from the configured HTTPS origin".into());
            }
        }
        Ok(update)
    }

    async fn fetch<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        version: &str,
    ) -> Result<Pending, String> {
        let update = self
            .query(app)
            .await?
            .ok_or("Release no longer available")?;
        if update.version != version || version.is_empty() {
            return Err("Release changed. Review again".into());
        }
        let bytes = update
            .download(|_, _| {}, || {})
            .await
            .map_err(|e| match e {
                tauri_plugin_updater::Error::Minisign(_) => "Invalid installer signature",
                tauri_plugin_updater::Error::SignedVersionMismatch { .. }
                | tauri_plugin_updater::Error::MissingSignedVersion => {
                    "Installer version not authenticated"
                }
                _ => "Download or signature verification failed. Existing version retained",
            })?;
        // 2.12.0 is compatible with Tauri 2.10. Add an independent verification
        // with minisign-verify 0.3 and require exactly one signed version.
        verify(&self.key, &update.signature, &bytes, &update.version)?;
        Ok(Pending { update, bytes })
    }
}

fn verify(key: &str, signature: &str, bytes: &[u8], version: &str) -> Result<(), String> {
    let public = PublicKey::decode(&decode(key)?).map_err(|_| "Invalid public key")?;
    let signature =
        Signature::decode(&decode(signature)?).map_err(|_| "Invalid signature format")?;
    public
        .verify(bytes, &signature, true)
        .map_err(|_| "Invalid installer signature")?;
    let mut signed = signature
        .trusted_comment()
        .split('\t')
        .filter_map(|field| field.strip_prefix("version:"));
    if signed.next() != Some(version) || signed.next().is_some() {
        return Err("Installer version not authenticated".into());
    }
    Ok(())
}

pub async fn check<R: Runtime>(app: &AppHandle<R>) -> Result<Value, String> {
    let Some(src) = source(ENDPOINT, PUBLIC_KEY)? else {
        let installed = &app.package_info().version;
        return github::check(
            [installed.major, installed.minor, installed.patch],
            !installed.pre.is_empty(),
        ).await;
    };
    match src.query(app).await? {
        Some(update) => Ok(
            json!({"channel":"signed","configured":true,"available":true,"version":update.version,
            "notes": update.body.unwrap_or_default().chars().take(8192).collect::<String>()}),
        ),
        None => Ok(json!({"channel":"signed","configured":true,"available":false})),
    }
}

/// Invoke only for a confirmed version. The host must recheck idle state after download.
pub async fn download<R: Runtime>(app: &AppHandle<R>, version: &str) -> Result<Pending, String> {
    source(ENDPOINT, PUBLIC_KEY)?
        .ok_or("In-app installation requires a configured signed update source")?
        .fetch(app, version)
        .await
}

/// Owns both checked bytes and the matching update; opaque and single-use.
pub struct Pending {
    update: Update,
    bytes: Vec<u8>,
}
impl Pending {
    pub fn install(self) -> Result<(), String> {
        self.update
            .install(self.bytes)
            .map_err(|_| "Could not launch the verified installer".into())
    }
}

#[cfg(test)]
mod tests;

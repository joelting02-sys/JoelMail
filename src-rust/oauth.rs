use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::{URL_SAFE_NO_PAD};
use base64::Engine;
use chrono::Utc;
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{broadcast, oneshot, Mutex};
use url::Url;

use crate::models::{AccountSecret, OAuthConfiguredFlags, SseEvent};
use crate::store::AppStore;

const GOOGLE_CLIENT_ID: Option<&str> = option_env!("GOOGLE_CLIENT_ID");
const GOOGLE_CLIENT_SECRET: Option<&str> = option_env!("GOOGLE_CLIENT_SECRET");
const MICROSOFT_CLIENT_ID: Option<&str> = option_env!("MICROSOFT_CLIENT_ID");

fn non_empty(opt: Option<&str>) -> Option<&str> {
    opt.map(str::trim).filter(|s| !s.is_empty())
}

pub fn configured_flags() -> OAuthConfiguredFlags {
    OAuthConfiguredFlags {
        google: non_empty(GOOGLE_CLIENT_ID).is_some() && non_empty(GOOGLE_CLIENT_SECRET).is_some(),
        microsoft: non_empty(MICROSOFT_CLIENT_ID).is_some(),
    }
}

fn random_b64url(len: usize) -> String {
    let mut buf = vec![0u8; len];
    rand::thread_rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(buf)
}

fn pkce_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

#[derive(Debug, Deserialize)]
struct TokenResp {
    access_token: String,
    #[serde(default)]
    refresh_token: String,
    #[serde(default)]
    expires_in: i64,
    #[serde(default)]
    id_token: String,
    #[serde(default)]
    scope: String,
}

#[derive(Debug, Deserialize)]
struct UserInfoResp {
    #[serde(default)]
    email: String,
    #[serde(default)]
    mail: String,
    #[serde(default, rename = "userPrincipalName")]
    user_principal_name: String,
}

pub struct OAuthManager {
    cancel_tx: Mutex<Option<oneshot::Sender<()>>>,
    http: reqwest::Client,
}

impl OAuthManager {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();
        Self {
            cancel_tx: Mutex::new(None),
            http,
        }
    }

    pub async fn cancel(&self) {
        if let Some(tx) = self.cancel_tx.lock().await.take() {
            let _ = tx.send(());
        }
    }

    pub async fn start_flow(
        self: &Arc<Self>,
        provider: String,
        category_id: String,
        login_hint: String,
        store: Arc<AppStore>,
        events_tx: broadcast::Sender<SseEvent>,
    ) -> Result<String, String> {
        let (client_id, client_secret, auth_base, token_url, scopes) = match provider.as_str() {
            "google" => {
                let cid = non_empty(GOOGLE_CLIENT_ID)
                    .ok_or_else(|| "Google OAuth 未配置（缺少编译期 GOOGLE_CLIENT_ID）".to_string())?;
                let sec = non_empty(GOOGLE_CLIENT_SECRET)
                    .ok_or_else(|| "Google OAuth 未配置（缺少编译期 GOOGLE_CLIENT_SECRET）".to_string())?;
                (
                    cid.to_string(),
                    Some(sec.to_string()),
                    "https://accounts.google.com/o/oauth2/v2/auth",
                    "https://oauth2.googleapis.com/token",
                    "https://mail.google.com/ https://www.googleapis.com/auth/userinfo.email openid",
                )
            }
            "microsoft" => {
                let cid = non_empty(MICROSOFT_CLIENT_ID)
                    .ok_or_else(|| "Microsoft OAuth 未配置（缺少编译期 MICROSOFT_CLIENT_ID）".to_string())?;
                (
                    cid.to_string(),
                    None,
                    "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
                    "https://login.microsoftonline.com/common/oauth2/v2.0/token",
                    "https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access openid email",
                )
            }
            _ => return Err(format!("Unsupported OAuth provider: {provider}")),
        };

        self.cancel().await;

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|e| format!("无法启动本地 OAuth 回调端口：{e}"))?;
        let port = listener
            .local_addr()
            .map_err(|e| format!("读取本地回调端口失败：{e}"))?
            .port();
        let redirect_uri = format!("http://localhost:{port}/callback");
        let verifier = random_b64url(32);
        let challenge = pkce_challenge(&verifier);
        let state = random_b64url(16);

        let mut url = Url::parse(auth_base).map_err(|e| e.to_string())?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs
                .append_pair("client_id", &client_id)
                .append_pair("response_type", "code")
                .append_pair("redirect_uri", &redirect_uri)
                .append_pair("scope", scopes)
                .append_pair("state", &state)
                .append_pair("code_challenge", &challenge)
                .append_pair("code_challenge_method", "S256");
            if provider == "google" {
                pairs.append_pair("access_type", "offline");
                if login_hint.trim().is_empty() {
                    pairs.append_pair("prompt", "select_account consent");
                } else {
                    pairs.append_pair("prompt", "consent");
                    pairs.append_pair("login_hint", login_hint.trim());
                }
            } else {
                pairs.append_pair("prompt", "select_account");
                if !login_hint.trim().is_empty() {
                    pairs.append_pair("login_hint", login_hint.trim());
                }
            }
        }
        let auth_url = url.to_string();

        let (cancel_tx, mut cancel_rx) = oneshot::channel::<()>();
        *self.cancel_tx.lock().await = Some(cancel_tx);

        let _ = events_tx.send(SseEvent {
            kind: "oauth_started".to_string(),
            payload: serde_json::json!({ "provider": provider, "authUrl": auth_url }),
        });

        let mgr = Arc::clone(self);
        let token_url = token_url.to_string();
        let provider_bg = provider.clone();
        tokio::spawn(async move {
            let result = tokio::select! {
                _ = &mut cancel_rx => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_cancelled".to_string(),
                        payload: serde_json::json!({}),
                    });
                    return;
                }
                _ = tokio::time::sleep(Duration::from_secs(300)) => {
                    Err("OAuth 登录超时（5 分钟内未收到浏览器回调）".to_string())
                }
                res = wait_for_callback(listener, &state) => res,
            };

            let code = match result {
                Ok(c) => c,
                Err(e) => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_error".to_string(),
                        payload: serde_json::json!({ "provider": provider_bg, "error": e }),
                    });
                    return;
                }
            };

            let mut form = vec![
                ("client_id", client_id.as_str()),
                ("code", code.as_str()),
                ("code_verifier", verifier.as_str()),
                ("grant_type", "authorization_code"),
                ("redirect_uri", redirect_uri.as_str()),
            ];
            let sec_holder = client_secret.clone().unwrap_or_default();
            if client_secret.is_some() {
                form.push(("client_secret", sec_holder.as_str()));
            }

            let tok_res = mgr.http.post(&token_url).form(&form).send().await;
            let tokens = match tok_res {
                Ok(resp) => {
                    let status = resp.status();
                    let body = resp.text().await.unwrap_or_default();
                    if !status.is_success() {
                        Err(format!("换取令牌失败 ({}): {body}", status.as_u16()))
                    } else {
                        serde_json::from_str::<TokenResp>(&body)
                            .map_err(|e| format!("解析令牌响应失败: {e}"))
                    }
                }
                Err(e) => Err(format!("请求令牌接口失败: {e}")),
            };

            let tokens = match tokens {
                Ok(t) => t,
                Err(e) => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_error".to_string(),
                        payload: serde_json::json!({ "provider": provider_bg, "error": e }),
                    });
                    return;
                }
            };

            if provider_bg == "google"
                && !tokens.scope.is_empty()
                && !tokens.scope.contains("mail.google.com")
            {
                let _ = events_tx.send(SseEvent {
                    kind: "oauth_error".to_string(),
                    payload: serde_json::json!({
                        "provider": provider_bg,
                        "error": "Google 授权未勾选「读写 Gmail 邮件」权限。请重新点击 Google 登录，并在授权页面勾选「读取、撰写、发送和永久删除 Gmail 中的所有电子邮件」复选框。"
                    }),
                });
                return;
            }

            let email = match mgr.fetch_user_email(&provider_bg, &tokens).await {
                Ok(e) if !e.is_empty() => e,
                Ok(_) => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_error".to_string(),
                        payload: serde_json::json!({ "provider": provider_bg, "error": "未能从授权结果读取邮箱地址" }),
                    });
                    return;
                }
                Err(e) => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_error".to_string(),
                        payload: serde_json::json!({ "provider": provider_bg, "error": e }),
                    });
                    return;
                }
            };

            let secret = AccountSecret {
                access_token: tokens.access_token,
                refresh_token: tokens.refresh_token,
                password: String::new(),
                expires_at: Utc::now().timestamp() + tokens.expires_in.max(300),
            };

            match store.upsert_oauth_account(&provider_bg, &email, &category_id, &secret) {
                Ok((acc, created)) => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_success".to_string(),
                        payload: serde_json::json!({
                            "provider": provider_bg,
                            "email": acc.email,
                            "account": acc,
                            "created": created
                        }),
                    });
                }
                Err(e) => {
                    let _ = events_tx.send(SseEvent {
                        kind: "oauth_error".to_string(),
                        payload: serde_json::json!({ "provider": provider_bg, "error": e }),
                    });
                }
            }
        });

        Ok(auth_url)
    }

    async fn fetch_user_email(&self, provider: &str, tokens: &TokenResp) -> Result<String, String> {
        if !tokens.id_token.is_empty() {
            if let Some(email) = extract_email_from_jwt(&tokens.id_token) {
                if !email.is_empty() {
                    return Ok(email);
                }
            }
        }
        let endpoint = if provider == "google" {
            "https://www.googleapis.com/oauth2/v2/userinfo"
        } else {
            "https://graph.microsoft.com/v1.0/me"
        };
        let resp = self
            .http
            .get(endpoint)
            .bearer_auth(&tokens.access_token)
            .send()
            .await
            .map_err(|e| format!("查询用户信息失败: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("用户信息接口异常: HTTP {}", resp.status().as_u16()));
        }
        let info: UserInfoResp = resp
            .json()
            .await
            .map_err(|e| format!("解析用户信息失败: {e}"))?;
        if !info.email.is_empty() {
            Ok(info.email)
        } else if !info.mail.is_empty() {
            Ok(info.mail)
        } else {
            Ok(info.user_principal_name)
        }
    }

    pub async fn ensure_fresh_access_token(
        &self,
        store: &AppStore,
        account_id: &str,
        provider: &str,
    ) -> Result<String, String> {
        let mut secret = store.get_account_secret(account_id)?;
        let now = Utc::now().timestamp();
        if !secret.access_token.is_empty() && secret.expires_at > now + 300 {
            return Ok(secret.access_token);
        }
        if secret.refresh_token.is_empty() {
            if !secret.access_token.is_empty() {
                return Ok(secret.access_token);
            }
            return Err("OAuth 令牌缺失，请重新授权".to_string());
        }
        let (token_url, client_id, client_secret) = match provider {
            "google" => (
                "https://oauth2.googleapis.com/token",
                non_empty(GOOGLE_CLIENT_ID).ok_or_else(|| "缺少 GOOGLE_CLIENT_ID".to_string())?,
                non_empty(GOOGLE_CLIENT_SECRET),
            ),
            "microsoft" => (
                "https://login.microsoftonline.com/common/oauth2/v2.0/token",
                non_empty(MICROSOFT_CLIENT_ID).ok_or_else(|| "缺少 MICROSOFT_CLIENT_ID".to_string())?,
                None,
            ),
            _ => return Err(format!("Unsupported provider: {provider}")),
        };

        let mut form = vec![
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", secret.refresh_token.as_str()),
        ];
        if let Some(sec) = client_secret {
            form.push(("client_secret", sec));
        }

        let resp = self
            .http
            .post(token_url)
            .form(&form)
            .send()
            .await
            .map_err(|e| format!("刷新 OAuth 令牌失败: {e}"))?;
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(format!("刷新 OAuth 令牌被拒绝 ({}): {body}", status.as_u16()));
        }
        let parsed: TokenResp =
            serde_json::from_str(&body).map_err(|e| format!("解析刷新令牌响应失败: {e}"))?;
        secret.access_token = parsed.access_token.clone();
        if !parsed.refresh_token.is_empty() {
            secret.refresh_token = parsed.refresh_token;
        }
        secret.expires_at = now + parsed.expires_in.max(300);
        store.save_account_secret(account_id, &secret)?;
        Ok(secret.access_token)
    }
}

fn extract_email_from_jwt(jwt: &str) -> Option<String> {
    let mut parts = jwt.split('.');
    let _hdr = parts.next()?;
    let payload = parts.next()?;
    let decoded = URL_SAFE_NO_PAD
        .decode(payload)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(payload))
        .ok()?;
    let v: serde_json::Value = serde_json::from_slice(&decoded).ok()?;
    v.get("email")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            v.get("preferred_username")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string())
        })
}

async fn wait_for_callback(listener: TcpListener, expected_state: &str) -> Result<String, String> {
    loop {
        let (mut stream, _) = listener
            .accept()
            .await
            .map_err(|e| format!("accept callback failed: {e}"))?;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).await.unwrap_or(0);
        if n == 0 {
            continue;
        }
        let req = String::from_utf8_lossy(&buf[..n]);
        let first_line = req.lines().next().unwrap_or("");
        let path = first_line.split_whitespace().nth(1).unwrap_or("/");
        if path.starts_with("/favicon") {
            let _ = stream
                .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
                .await;
            continue;
        }

        let full = format!("http://localhost{path}");
        let parsed = Url::parse(&full).map_err(|e| e.to_string())?;
        let mut code = String::new();
        let mut state = String::new();
        let mut oauth_err = String::new();
        let mut oauth_desc = String::new();
        for (k, v) in parsed.query_pairs() {
            match k.as_ref() {
                "code" => code = v.into_owned(),
                "state" => state = v.into_owned(),
                "error" => oauth_err = v.into_owned(),
                "error_description" => oauth_desc = v.into_owned(),
                _ => {}
            }
        }

        let (ok, html) = if !oauth_err.is_empty() {
            (
                false,
                callback_html(
                    false,
                    "授权未完成",
                    &format!("{oauth_err} {oauth_desc}"),
                ),
            )
        } else if state != expected_state || code.is_empty() {
            (false, callback_html(false, "安全校验失败", "State 不匹配或缺少授权码"))
        } else {
            (true, callback_html(true, "登录成功", "已安全返回 JoelMail，可以关闭此浏览器标签页。"))
        };

        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            html.len(),
            html
        );
        let _ = stream.write_all(resp.as_bytes()).await;
        let _ = stream.shutdown().await;

        if !oauth_err.is_empty() {
            return Err(if oauth_desc.is_empty() {
                oauth_err
            } else {
                format!("{oauth_err}: {oauth_desc}")
            });
        }
        if !ok {
            return Err("OAuth state mismatch or missing code".to_string());
        }
        return Ok(code);
    }
}

fn callback_html(ok: bool, title: &str, detail: &str) -> String {
    let badge_bg = if ok { "#ddf9e4" } else { "#feecec" };
    let badge_fg = if ok { "#065a39" } else { "#b91c1c" };
    let icon = if ok { "✓" } else { "!" };
    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><title>JoelMail</title>
<style>body{{margin:0;height:100vh;display:flex;align-items:center;justify-content:center;background:#f5f5f5;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#0a0a0a}}
.card{{background:#fff;border:1px solid rgba(10,10,10,.08);border-radius:14px;padding:32px 36px;max-width:400px;text-align:center;box-shadow:0 8px 24px rgba(0,0,0,.06)}}
.badge{{width:44px;height:44px;border-radius:999px;background:{badge_bg};color:{badge_fg};display:inline-flex;align-items:center;justify-content:center;font-size:20px;font-weight:700;margin-bottom:14px}}
h1{{font-size:18px;margin:0 0 8px}}p{{font-size:13.5px;color:#52525b;line-height:1.5;margin:0}}</style></head>
<body><div class="card"><div class="badge">{icon}</div><h1>{title}</h1><p>{detail}</p></div></body></html>"#
    )
}

use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{Message, SmtpTransport, Transport};

use crate::models::SendMailRequest;
use crate::oauth::OAuthManager;
use crate::store::AppStore;

fn parse_mailbox(raw: &str) -> Result<Mailbox, String> {
    raw.trim()
        .parse::<Mailbox>()
        .map_err(|e| format!("无效的邮箱地址 \"{raw}\": {e}"))
}

pub async fn send_mail(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    req: SendMailRequest,
) -> Result<(), String> {
    let Some(acc) = store.get_account(&req.account_id)? else {
        return Err("发件账户不存在".to_string());
    };
    if req.to.iter().all(|s| s.trim().is_empty()) {
        return Err("请至少填写一个收件人".to_string());
    }

    let from_str = if !acc.display_name.trim().is_empty() {
        format!("{} <{}>", acc.display_name.trim().replace(['<', '>'], ""), acc.email)
    } else {
        acc.email.clone()
    };

    let mut builder = Message::builder()
        .from(parse_mailbox(&from_str)?)
        .subject(req.subject.trim());

    for t in &req.to {
        let trimmed = t.trim();
        if !trimmed.is_empty() {
            builder = builder.to(parse_mailbox(trimmed)?);
        }
    }
    for c in &req.cc {
        let trimmed = c.trim();
        if !trimmed.is_empty() {
            builder = builder.cc(parse_mailbox(trimmed)?);
        }
    }
    for b in &req.bcc {
        let trimmed = b.trim();
        if !trimmed.is_empty() {
            builder = builder.bcc(parse_mailbox(trimmed)?);
        }
    }
    if !req.in_reply_to.trim().is_empty() {
        builder = builder.in_reply_to(req.in_reply_to.trim().to_string());
    }
    if !req.references.trim().is_empty() {
        builder = builder.references(req.references.trim().to_string());
    }

    let text_body = if !req.body_text.is_empty() {
        req.body_text.clone()
    } else {
        req.body_html.clone()
    };
    let content_part = if !req.body_html.trim().is_empty() {
        MultiPart::alternative()
            .singlepart(SinglePart::plain(text_body))
            .singlepart(SinglePart::html(req.body_html.clone()))
    } else {
        MultiPart::alternative().singlepart(SinglePart::plain(text_body))
    };

    let email = if req.attachments.is_empty() {
        builder
            .multipart(content_part)
            .map_err(|e| format!("构造邮件失败: {e}"))?
    } else {
        let mut mixed = MultiPart::mixed().multipart(content_part);
        for att in &req.attachments {
            let bytes = STANDARD
                .decode(att.content_base64.trim())
                .map_err(|e| format!("解码附件 {} 失败: {e}", att.filename))?;
            let ct = ContentType::parse(&att.content_type)
                .unwrap_or_else(|_| ContentType::parse("application/octet-stream").unwrap());
            mixed = mixed.singlepart(Attachment::new(att.filename.clone()).body(bytes, ct));
        }
        builder
            .multipart(mixed)
            .map_err(|e| format!("构造带附件邮件失败: {e}"))?
    };

    let (auth_user, auth_secret, is_oauth) = if acc.auth_type == "oauth2" {
        let token = oauth
            .ensure_fresh_access_token(&store, &acc.id, &acc.oauth_provider)
            .await?;
        (acc.email.clone(), token, true)
    } else {
        let pw = store.get_account_secret(&acc.id)?.password;
        let user = if acc.username.is_empty() {
            acc.email.clone()
        } else {
            acc.username.clone()
        };
        (user, pw, false)
    };

    let is_google_oauth = acc.auth_type == "oauth2" && acc.oauth_provider == "google";
    if is_google_oauth && acc.smtp_host == "gmail-api" {
        let raw_bytes = email.formatted();
        return crate::gmail_api::send_raw_message(&auth_secret, &raw_bytes).await;
    }

    let raw_for_fallback = if is_google_oauth {
        Some((auth_secret.clone(), email.formatted()))
    } else {
        None
    };

    let host = acc.smtp_host.clone();
    let port = acc.smtp_port;
    let sec = acc.smtp_security.clone();

    let send_res: Result<(), String> = tokio::task::spawn_blocking(move || {
        let mut transport_builder = match sec.as_str() {
            "starttls" => SmtpTransport::starttls_relay(&host)
                .map_err(|e| format!("SMTP STARTTLS 连接配置失败: {e}"))?
                .port(port),
            "none" => SmtpTransport::builder_dangerous(&host).port(port),
            _ => {
                let tls_params = TlsParameters::new(host.clone())
                    .map_err(|e| format!("SMTP TLS 参数错误: {e}"))?;
                SmtpTransport::relay(&host)
                    .map_err(|e| format!("SMTP SSL/TLS 连接配置失败: {e}"))?
                    .port(port)
                    .tls(Tls::Wrapper(tls_params))
            }
        };
        if is_oauth {
            transport_builder = transport_builder
                .authentication(vec![Mechanism::Xoauth2])
                .credentials(Credentials::new(auth_user, auth_secret));
        } else {
            transport_builder =
                transport_builder.credentials(Credentials::new(auth_user, auth_secret));
        }
        let mailer = transport_builder.build();
        mailer
            .send(&email)
            .map_err(|e| format!("发送邮件失败: {e}"))?;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Err(ref err) = send_res {
        if let Some((tok, raw_bytes)) = raw_for_fallback {
            let looks_auth_fail = err.contains("535")
                || err.contains("Invalid credentials")
                || err.contains("Authentication");
            if looks_auth_fail {
                if crate::gmail_api::send_raw_message(&tok, &raw_bytes)
                    .await
                    .is_ok()
                {
                    let _ = store.set_account_transport(&acc.id, &acc.imap_host, "gmail-api");
                    return Ok(());
                }
            }
        }
    }
    send_res
}

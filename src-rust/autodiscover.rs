use std::time::Duration;

use serde::Deserialize;

use crate::models::EmailConfigSuggestion;

#[derive(Debug, Deserialize)]
struct DohResponse {
    #[serde(rename = "Answer", default)]
    answer: Vec<DohAnswer>,
}

#[derive(Debug, Deserialize)]
struct DohAnswer {
    #[serde(rename = "type", default)]
    rtype: u16,
    #[serde(default)]
    data: String,
}

async fn doh_query(client: &reqwest::Client, domain: &str, rtype: &str) -> Vec<DohAnswer> {
    let cf_url = format!("https://cloudflare-dns.com/dns-query?name={domain}&type={rtype}");
    if let Ok(resp) = client
        .get(&cf_url)
        .header("Accept", "application/dns-json")
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(parsed) = resp.json::<DohResponse>().await {
                if !parsed.answer.is_empty() {
                    return parsed.answer;
                }
            }
        }
    }
    let google_url = format!("https://dns.google/resolve?name={domain}&type={rtype}");
    if let Ok(resp) = client.get(&google_url).send().await {
        if resp.status().is_success() {
            if let Ok(parsed) = resp.json::<DohResponse>().await {
                return parsed.answer;
            }
        }
    }
    Vec::new()
}

fn parse_mx_records(answers: &[DohAnswer]) -> Option<String> {
    let mut records: Vec<(u16, String)> = answers
        .iter()
        .filter(|a| a.rtype == 15)
        .filter_map(|a| {
            let mut parts = a.data.split_whitespace();
            let pref = parts.next()?.parse::<u16>().ok()?;
            let host = parts.next()?.trim_end_matches('.').to_lowercase();
            if host.is_empty() {
                None
            } else {
                Some((pref, host))
            }
        })
        .collect();
    records.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    records.into_iter().next().map(|(_, h)| h)
}

fn parse_txt_records(answers: &[DohAnswer]) -> Vec<String> {
    answers
        .iter()
        .filter(|a| a.rtype == 16)
        .map(|a| a.data.trim().trim_matches('"').to_string())
        .collect()
}

pub async fn detect_email_config(email: &str) -> EmailConfigSuggestion {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
        .unwrap_or_default();

    let domain = extract_domain(email);
    if domain.is_empty() {
        return EmailConfigSuggestion::default();
    }
    if let Some(mut preset) = builtin_preset(&domain) {
        preset.domain = domain;
        return preset;
    }

    let mx_answers = doh_query(&client, &domain, "MX").await;
    let mx_host = parse_mx_records(&mx_answers);
    let txt_records = if mx_host.is_none() {
        parse_txt_records(&doh_query(&client, &domain, "TXT").await)
    } else {
        Vec::new()
    };

    let parent_mx = if mx_host.is_none() {
        if let Some(parent) = parent_domain(&domain) {
            parse_mx_records(&doh_query(&client, &parent, "MX").await)
        } else {
            None
        }
    } else {
        None
    };

    classify_from_dns(email, mx_host.as_deref(), &txt_records, parent_mx.as_deref())
}

fn extract_domain(email: &str) -> String {
    let clean = email.trim().to_lowercase();
    let Some((_, dom)) = clean.rsplit_once('@') else {
        return String::new();
    };
    let d = dom.trim().trim_matches('.');
    if d.contains('.') {
        d.to_string()
    } else {
        String::new()
    }
}

fn host_matches_suffix(host: &str, suffix: &str) -> bool {
    host == suffix || host.ends_with(&format!(".{suffix}"))
}

fn parent_domain(domain: &str) -> Option<String> {
    let parts: Vec<&str> = domain.trim_matches('.').split('.').collect();
    if parts.len() < 3 {
        return None;
    }
    let candidate = parts[1..].join(".");
    const TWO_LABEL_PUBLIC: &[&str] = &[
        "gov.my", "edu.my", "com.my", "org.my", "net.my", "co.uk", "ac.uk", "org.uk", "com.cn",
        "edu.cn", "gov.cn", "com.au", "co.jp", "com.sg", "com.tw", "com.hk",
    ];
    if TWO_LABEL_PUBLIC.contains(&candidate.as_str()) {
        return None;
    }
    Some(candidate)
}

fn builtin_preset(domain: &str) -> Option<EmailConfigSuggestion> {
    let make = |id: &str,
                name: &str,
                auth: &str,
                oauth: &str,
                ih: &str,
                ip: u16,
                isec: &str,
                sh: &str,
                sp: u16,
                ssec: &str,
                note: &str| EmailConfigSuggestion {
        domain: domain.to_string(),
        provider_id: id.to_string(),
        provider_name: name.to_string(),
        auth_method: auth.to_string(),
        oauth_provider: oauth.to_string(),
        imap_host: ih.to_string(),
        imap_port: ip,
        imap_security: isec.to_string(),
        smtp_host: sh.to_string(),
        smtp_port: sp,
        smtp_security: ssec.to_string(),
        note_code: note.to_string(),
        ..Default::default()
    };

    match domain {
        "gmail.com" | "googlemail.com" => Some(make(
            "google", "Gmail", "oauth2", "google", "imap.gmail.com", 993, "tls",
            "smtp.gmail.com", 587, "starttls", "google_workspace",
        )),
        "outlook.com" | "hotmail.com" | "live.com" | "msn.com" => Some(make(
            "microsoft", "Outlook / Microsoft", "oauth2", "microsoft", "outlook.office365.com",
            993, "tls", "smtp.office365.com", 587, "starttls", "microsoft_365",
        )),
        "qq.com" | "foxmail.com" => Some(make(
            "qq", "QQ 邮箱", "password", "", "imap.qq.com", 993, "tls", "smtp.qq.com", 465,
            "tls", "app_password_qq",
        )),
        "163.com" => Some(make(
            "netease163", "网易 163 邮箱", "password", "", "imap.163.com", 993, "tls",
            "smtp.163.com", 465, "tls", "app_password_163",
        )),
        "126.com" => Some(make(
            "netease126", "网易 126 邮箱", "password", "", "imap.126.com", 993, "tls",
            "smtp.126.com", 465, "tls", "app_password_163",
        )),
        "yeah.net" => Some(make(
            "yeah", "网易 Yeah 邮箱", "password", "", "imap.yeah.net", 993, "tls",
            "smtp.yeah.net", 465, "tls", "app_password_163",
        )),
        "aliyun.com" => Some(make(
            "aliyun", "阿里云邮箱", "password", "", "imap.aliyun.com", 993, "tls",
            "smtp.aliyun.com", 465, "tls", "",
        )),
        "icloud.com" | "me.com" | "mac.com" => Some(make(
            "icloud", "iCloud Mail", "password", "", "imap.mail.me.com", 993, "tls",
            "smtp.mail.me.com", 587, "starttls", "app_password_icloud",
        )),
        "yahoo.com" | "ymail.com" | "yahoo.co.uk" | "yahoo.ca" | "yahoo.com.my" => Some(make(
            "yahoo", "Yahoo Mail", "password", "", "imap.mail.yahoo.com", 993, "tls",
            "smtp.mail.yahoo.com", 587, "starttls", "app_password_yahoo",
        )),
        "fastmail.com" | "fastmail.fm" => Some(make(
            "fastmail", "Fastmail", "password", "", "imap.fastmail.com", 993, "tls",
            "smtp.fastmail.com", 587, "starttls", "",
        )),
        "zoho.com" | "zohomail.com" => Some(make(
            "zoho", "Zoho Mail", "password", "", "imap.zoho.com", 993, "tls", "smtp.zoho.com",
            587, "starttls", "",
        )),
        "gmx.com" | "gmx.net" | "gmx.de" => Some(make(
            "gmx", "GMX Mail", "password", "", "imap.gmx.com", 993, "tls", "mail.gmx.com", 587,
            "starttls", "",
        )),
        "mail.com" => Some(make(
            "mailcom", "Mail.com", "password", "", "imap.mail.com", 993, "tls", "smtp.mail.com",
            587, "starttls", "",
        )),
        _ => None,
    }
}

fn match_mx_provider(mx: &str) -> Option<EmailConfigSuggestion> {
    let make = |id: &str,
                name: &str,
                auth: &str,
                oauth: &str,
                ih: &str,
                ip: u16,
                isec: &str,
                sh: &str,
                sp: u16,
                ssec: &str,
                note: &str| EmailConfigSuggestion {
        provider_id: id.to_string(),
        provider_name: name.to_string(),
        auth_method: auth.to_string(),
        oauth_provider: oauth.to_string(),
        imap_host: ih.to_string(),
        imap_port: ip,
        imap_security: isec.to_string(),
        smtp_host: sh.to_string(),
        smtp_port: sp,
        smtp_security: ssec.to_string(),
        note_code: note.to_string(),
        ..Default::default()
    };

    if host_matches_suffix(mx, "google.com") || host_matches_suffix(mx, "googlemail.com") {
        Some(make(
            "google", "Google Workspace", "oauth2", "google", "imap.gmail.com", 993, "tls",
            "smtp.gmail.com", 587, "starttls", "google_workspace",
        ))
    } else if host_matches_suffix(mx, "protection.outlook.com")
        || host_matches_suffix(mx, "outlook.com")
    {
        Some(make(
            "microsoft", "Microsoft 365", "oauth2", "microsoft", "outlook.office365.com", 993,
            "tls", "smtp.office365.com", 587, "starttls", "microsoft_365",
        ))
    } else if host_matches_suffix(mx, "exmail.qq.com")
        || host_matches_suffix(mx, "mxbiz1.qq.com")
        || host_matches_suffix(mx, "mxbiz2.qq.com")
        || host_matches_suffix(mx, "qq.com")
    {
        Some(make(
            "qq-exmail", "腾讯企业邮", "password", "", "imap.exmail.qq.com", 993, "tls",
            "smtp.exmail.qq.com", 465, "tls", "app_password_qq",
        ))
    } else if host_matches_suffix(mx, "mxhichina.com") || host_matches_suffix(mx, "aliyun.com") {
        Some(make(
            "aliyun-qiye", "阿里企业邮", "password", "", "imap.qiye.aliyun.com", 993, "tls",
            "smtp.qiye.aliyun.com", 465, "tls", "",
        ))
    } else if host_matches_suffix(mx, "qiye.163.com") || host_matches_suffix(mx, "ym.163.com") {
        Some(make(
            "netease-qiye", "网易企业邮", "password", "", "imaphz.qiye.163.com", 993, "tls",
            "smtphz.qiye.163.com", 465, "tls", "",
        ))
    } else if host_matches_suffix(mx, "feishu.cn") || host_matches_suffix(mx, "larksuite.com") {
        Some(make(
            "feishu", "飞书邮箱", "password", "", "imap.feishu.cn", 993, "tls",
            "smtp.feishu.cn", 465, "tls", "",
        ))
    } else if host_matches_suffix(mx, "zoho.com")
        || host_matches_suffix(mx, "zoho.eu")
        || host_matches_suffix(mx, "zoho.com.au")
        || host_matches_suffix(mx, "zoho.in")
    {
        Some(make(
            "zoho", "Zoho Mail", "password", "", "imap.zoho.com", 993, "tls", "smtp.zoho.com",
            587, "starttls", "",
        ))
    } else if host_matches_suffix(mx, "messagingengine.com") {
        Some(make(
            "fastmail", "Fastmail", "password", "", "imap.fastmail.com", 993, "tls",
            "smtp.fastmail.com", 587, "starttls", "",
        ))
    } else if host_matches_suffix(mx, "yahoodns.net") {
        Some(make(
            "yahoo", "Yahoo Mail", "password", "", "imap.mail.yahoo.com", 993, "tls",
            "smtp.mail.yahoo.com", 587, "starttls", "app_password_yahoo",
        ))
    } else if host_matches_suffix(mx, "icloud.com") || host_matches_suffix(mx, "me.com") {
        Some(make(
            "icloud", "iCloud Mail", "password", "", "imap.mail.me.com", 993, "tls",
            "smtp.mail.me.com", 587, "starttls", "app_password_icloud",
        ))
    } else {
        None
    }
}

pub fn classify_from_dns(
    email: &str,
    mx_host: Option<&str>,
    txt_records: &[String],
    parent_mx_host: Option<&str>,
) -> EmailConfigSuggestion {
    let domain = extract_domain(email);
    if domain.is_empty() {
        return EmailConfigSuggestion::default();
    }
    if let Some(mut p) = builtin_preset(&domain) {
        p.domain = domain;
        return p;
    }

    if let Some(mx_raw) = mx_host {
        let mx = mx_raw.trim_end_matches('.').to_lowercase();
        if let Some(mut m) = match_mx_provider(&mx) {
            m.domain = domain;
            m.mx_host = mx;
            return m;
        }
        let (ih, sh) = if mx.starts_with("mail.") {
            (mx.clone(), mx.clone())
        } else {
            (format!("imap.{domain}"), format!("smtp.{domain}"))
        };
        return EmailConfigSuggestion {
            domain: domain.clone(),
            provider_id: "custom".to_string(),
            provider_name: domain,
            auth_method: "password".to_string(),
            imap_host: ih,
            imap_port: 993,
            imap_security: "tls".to_string(),
            smtp_host: sh,
            smtp_port: 587,
            smtp_security: "starttls".to_string(),
            mx_host: mx,
            note_code: "custom_guessed".to_string(),
            ..Default::default()
        };
    }

    let google_verified = txt_records
        .iter()
        .any(|t| t.to_lowercase().contains("google-site-verification="));
    let parent_provider = parent_mx_host
        .and_then(|pmx| match_mx_provider(&pmx.trim_end_matches('.').to_lowercase()))
        .map(|m| m.provider_id)
        .filter(|id| id == "google" || id == "microsoft")
        .unwrap_or_default();

    if google_verified || parent_provider == "google" {
        return EmailConfigSuggestion {
            domain,
            provider_id: "google".to_string(),
            provider_name: "Google Workspace".to_string(),
            auth_method: "oauth2".to_string(),
            oauth_provider: "google".to_string(),
            imap_host: "imap.gmail.com".to_string(),
            imap_port: 993,
            imap_security: "tls".to_string(),
            smtp_host: "smtp.gmail.com".to_string(),
            smtp_port: 587,
            smtp_security: "starttls".to_string(),
            no_mx: true,
            google_site_verified: google_verified,
            parent_mx_provider: parent_provider,
            note_code: "no_mx_google_workspace".to_string(),
            ..Default::default()
        };
    }
    if parent_provider == "microsoft" {
        return EmailConfigSuggestion {
            domain,
            provider_id: "microsoft".to_string(),
            provider_name: "Microsoft 365".to_string(),
            auth_method: "oauth2".to_string(),
            oauth_provider: "microsoft".to_string(),
            imap_host: "outlook.office365.com".to_string(),
            imap_port: 993,
            imap_security: "tls".to_string(),
            smtp_host: "smtp.office365.com".to_string(),
            smtp_port: 587,
            smtp_security: "starttls".to_string(),
            no_mx: true,
            parent_mx_provider: parent_provider,
            note_code: "no_mx_microsoft_365".to_string(),
            ..Default::default()
        };
    }

    EmailConfigSuggestion {
        domain: domain.clone(),
        provider_id: "custom".to_string(),
        provider_name: domain.clone(),
        auth_method: "password".to_string(),
        imap_host: format!("imap.{domain}"),
        imap_port: 993,
        imap_security: "tls".to_string(),
        smtp_host: format!("smtp.{domain}"),
        smtp_port: 587,
        smtp_security: "starttls".to_string(),
        no_mx: true,
        note_code: "no_mx_domain".to_string(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parent_domain_rules() {
        assert_eq!(
            parent_domain("ge.rakyatdigital.gov.my").as_deref(),
            Some("rakyatdigital.gov.my")
        );
        assert_eq!(parent_domain("rakyatdigital.gov.my"), None);
        assert_eq!(parent_domain("a.b.com").as_deref(), Some("b.com"));
        assert_eq!(parent_domain("b.com"), None);
    }

    #[test]
    fn test_classify_presets_and_dns() {
        let qq = classify_from_dns("123@qq.com", None, &[], None);
        assert_eq!(qq.provider_id, "qq");
        assert_eq!(qq.imap_host, "imap.qq.com");

        let ws = classify_from_dns("s@nkl.edu.my", Some("aspmx.l.google.com."), &[], None);
        assert_eq!(ws.provider_id, "google");
        assert_eq!(ws.note_code, "google_workspace");

        let ms = classify_from_dns("a@corp.com", Some("corp-com.mail.protection.outlook.com"), &[], None);
        assert_eq!(ms.provider_id, "microsoft");
        assert_eq!(ms.note_code, "microsoft_365");

        let rd = classify_from_dns(
            "joel_tingzhunman1@ge.rakyatdigital.gov.my",
            None,
            &["google-site-verification=abc".to_string()],
            Some("smtp.google.com"),
        );
        assert!(rd.no_mx);
        assert!(rd.google_site_verified);
        assert_eq!(rd.parent_mx_provider, "google");
        assert_eq!(rd.note_code, "no_mx_google_workspace");

        let custom = classify_from_dns("me@example.org", Some("mail.example.org"), &[], None);
        assert_eq!(custom.imap_host, "mail.example.org");
        assert_eq!(custom.note_code, "custom_guessed");
    }
}

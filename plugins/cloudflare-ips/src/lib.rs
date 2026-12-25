//! The addresses Cloudflare connects from.

use nginr_plugin::{Addresses, fetch};

pub struct CloudflareIps;
nginr_plugin::plugin!(CloudflareIps {
    name: "cloudflare-ips",
    about: "Addresses of Cloudflare, for sites behind it",
    does: [addresses],
    hosts: ["api.cloudflare.com"],
});

impl Addresses for CloudflareIps {
    fn addresses() -> Result<Vec<String>, String> {
        let v = fetch("GET", "https://api.cloudflare.com/client/v4/ips", &[], "")?;
        let v = v.ok()?.json();
        let mut out = Vec::new();
        for k in ["ipv4_cidrs", "ipv6_cidrs"] {
            // half a list would lock people out
            let part = v["result"][k].as_array().filter(|a| !a.is_empty());
            let part = part.ok_or_else(|| format!("the answer has no {k}"))?;
            out.extend(part.iter().filter_map(|a| a.as_str()).map(str::to_string));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::{json, test::serve};

    #[test]
    fn both_families() {
        serve(|_| {
            let r = json!({"ipv4_cidrs": ["192.0.2.0/24"], "ipv6_cidrs": ["2001:db8::/32"]});
            (200, json!({"result": r}).to_string())
        });
        assert_eq!(
            CloudflareIps::addresses().unwrap(),
            ["192.0.2.0/24", "2001:db8::/32"]
        );
        serve(|_| {
            (
                200,
                json!({"result": {"ipv4_cidrs": ["192.0.2.0/24"]}}).to_string(),
            )
        });
        assert!(CloudflareIps::addresses().is_err());
    }
}

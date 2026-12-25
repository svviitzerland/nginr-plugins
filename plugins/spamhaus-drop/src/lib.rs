//! Networks that Spamhaus says are run by criminals.
//! (c) The Spamhaus Project SLU, see https://www.spamhaus.org/drop/terms/

use nginr_plugin::{Addresses, Value, fetch, serde_json};

pub struct SpamhausDrop;
nginr_plugin::plugin!(SpamhausDrop {
    name: "spamhaus-drop",
    about: "Networks run by criminals, by The Spamhaus Project",
    does: [addresses],
    hosts: ["www.spamhaus.org"],
});

impl Addresses for SpamhausDrop {
    fn addresses() -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in ["drop_v4", "drop_v6"] {
            let r = fetch(
                "GET",
                &format!("https://www.spamhaus.org/drop/{f}.json"),
                &[],
                "",
            )?;
            let r = r.ok()?;
            let lines = r.body.lines().map(serde_json::from_str::<Value>);
            let all: Vec<Value> = lines.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
            // the last line says how many there are
            let nets: Vec<&str> = all.iter().filter_map(|v| v["cidr"].as_str()).collect();
            let count = all.last().and_then(|v| v["records"].as_u64());
            if count != Some(nets.len() as u64) {
                return Err(format!("{f} is not complete"));
            }
            out.extend(nets.into_iter().map(str::to_string));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nginr_plugin::test::serve;

    #[test]
    fn a_whole_list_or_none() {
        let one = "{\"cidr\":\"192.0.2.0/24\"}\n";
        serve(move |_| {
            (
                200,
                format!("{one}{{\"type\":\"metadata\",\"records\":1}}\n"),
            )
        });
        assert_eq!(SpamhausDrop::addresses().unwrap().len(), 2);
        serve(move |_| (200, one.into()));
        assert!(SpamhausDrop::addresses().is_err());
    }
}

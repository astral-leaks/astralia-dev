#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_requires_explicit_loopback_http() {
        for invalid in ["", "https://localhost", "http://example.invalid:80", "http://192.0.2.1:80",
                        "http://127.0.0.1:0", "http://127.0.0.1:80/path"] {
            assert!(parse(invalid).is_err());
        }
        assert!(parse("http://127.0.0.1:80").is_ok());
        assert!(parse("http://[::1]:80/").is_ok());
    }

    #[test]
    fn current_region_query_and_fragment_are_preserved() {
        let base = "http://local.invalid";
        for suffix in ["/query_cur_region", "/query_cur_region?a=b&c=d", "/path#part"] {
            assert_eq!(rewrite_to(&format!("https://source.invalid{suffix}"), base),
                       Some(format!("{base}{suffix}")));
        }
        assert_eq!(rewrite_to("https://source.invalid?a=b", base), Some(format!("{base}/?a=b")));
        assert_eq!(rewrite_to("file:///asset", base), None);
    }
}


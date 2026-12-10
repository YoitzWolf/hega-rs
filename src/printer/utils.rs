

const __CHARS_SAFE: [char; 8] = ['.', '_', '-', '=', '~', '!', '&', '+'];
pub fn clean_filename(s: String) -> String {
    s.chars().filter(|c| c.is_alphanumeric() || __CHARS_SAFE.contains(c)).collect()
}

#[cfg(test)]
mod util_test{
    use std::assert_matches;
    use std::fs::File;
    use crate::printer::utils::clean_filename;

    #[test]
    fn test_clean_filename() {
        let s = "Abc&\"(99_-1.dot)!?@sol+.data.test.^t:xt".to_string();
        println!("before: {}", s);
        let s2 = clean_filename(s);
        println!("after: {}", s2);
        assert_matches!(
            File::create(s2),
            Ok(_)
        );
    }
}
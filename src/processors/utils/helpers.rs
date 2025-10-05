use sha2::{Sha256, Digest};

pub fn canonicalize_question(s: &str) -> String {
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.to_lowercase()
}

pub fn question_hash32(canonical: &str) -> [u8; 32] {
    let out = Sha256::digest(canonical.as_bytes());

    out.into()
}
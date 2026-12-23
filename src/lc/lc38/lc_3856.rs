// https://leetcode.com/problems/trim-trailing-vowels/
// 3856. Trim Trailing Vowels
pub struct Solution;
impl Solution {
    pub fn trim_trailing_vowels(s: String) -> String {
        let mut s = s;
        while s.ends_with(&['a', 'e', 'i', 'o', 'u']) {
            s.pop();
        }
        s
    }
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn trim_trailing_vowels() {
        assert_eq!(Solution::trim_trailing_vowels("idea".to_string()), "id");
        assert_eq!(Solution::trim_trailing_vowels("day".to_string()), "day");
        assert_eq!(Solution::trim_trailing_vowels("aeiou".to_string()), "");
    }
}

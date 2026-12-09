// https://leetcode.com/problems/vowel-consonant-score/
// 3813. Vowel Consonant Score
pub struct Solution;
impl Solution {
    pub fn vowel_consonant_score(s: String) -> i32 {
        let mut v = 0;
        let mut c = 0;
        for ch in s.chars() {
            if ch.is_ascii_alphabetic() {
                if "aeiou".contains(ch) {
                    v += 1;
                } else {
                    c += 1;
                }
            }
        }
        if c == 0 {
            0
        } else {
            v / c
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vowel_consonant_score() {
        assert_eq!(Solution::vowel_consonant_score("cooear".to_string()), 2);
        assert_eq!(Solution::vowel_consonant_score("axeyizou".to_string()), 1);
        assert_eq!(Solution::vowel_consonant_score("au 123".to_string()), 0);
    }
}

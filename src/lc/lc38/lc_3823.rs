// https://leetcode.com/problems/reverse-letters-then-special-characters-in-a-string/
// 3823. Reverse Letters Then Special Characters in a String
pub struct Solution;
impl Solution {
    fn reverse_matching(s: &mut [char], predicate: fn(char) -> bool) {
        if s.len() < 2 {
            return;
        }

        let mut i = 0;
        let mut j = s.len() - 1;
        while i < j {
            if !predicate(s[i]) {
                i += 1;
            } else if !predicate(s[j]) {
                j -= 1;
            } else {
                s.swap(i, j);
                i += 1;
                j -= 1;
            }
        }
    }

    pub fn reverse_by_type(s: String) -> String {
        let mut s = s.chars().collect::<Vec<char>>();
        Self::reverse_matching(&mut s, char::is_alphabetic);
        Self::reverse_matching(&mut s, |c| !c.is_alphabetic());
        s.into_iter().collect::<String>()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverse_by_type() {
        assert_eq!(
            Solution::reverse_by_type(")ebc#da@f(".to_string()),
            "(fad@cb#e)".to_string()
        );
        assert_eq!(Solution::reverse_by_type("z".to_string()), "z".to_string());
        assert_eq!(Solution::reverse_by_type(String::new()), String::new());
        assert_eq!(
            Solution::reverse_by_type("!@#$%^&*()".to_string()),
            ")(*&^%$#@!".to_string()
        );
    }
}

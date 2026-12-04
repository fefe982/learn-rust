// https://leetcode.com/problems/first-matching-character-from-both-ends/
// 3884. First Matching Character From Both Ends
pub struct Solution;
impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let s = s.as_bytes();
        let mut i = 0;
        let mut j = s.len() - 1;
        while i <= j {
            if s[i] == s[j] {
                return i as i32;
            }
            i += 1;
            j -= 1;
        }
        -1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_matching_index() {
        assert_eq!(Solution::first_matching_index("abcacbd".to_string()), 1);
        assert_eq!(Solution::first_matching_index("abc".to_string()), 1);
        assert_eq!(Solution::first_matching_index("abcdab".to_string()), -1);
    }
}

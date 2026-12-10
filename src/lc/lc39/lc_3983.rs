// https://leetcode.com/problems/subsequence-after-one-replacement/
// 3983. Subsequence After One Replacement
pub struct Solution;
impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        if s.len() > t.len() {
            return false;
        }
        if s.len() == 1 {
            return true;
        }
        let mut pre = vec![t.len(); s.len() - 1];
        let mut j = 0;
        for i in 0..s.len() - 1 {
            while j < t.len() && s[i] != t[j] {
                j += 1;
            }
            if j == t.len() {
                break;
            }
            pre[i] = j;
            j += 1;
        }
        if pre[s.len() - 2] + 1 < t.len() {
            return true;
        }
        let mut j = t.len();
        for i in (1..s.len()).rev() {
            while j > 0 && s[i] != t[j - 1] {
                j -= 1;
            }
            if j == 0 {
                return false;
            }
            if i > 1 && j > pre[i - 2] + 2 {
                return true;
            }
            j -= 1;
        }
        j > 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn can_make_subsequence() {
        assert_eq!(Solution::can_make_subsequence("x".to_string(), "y".to_string()), true);
        assert_eq!(
            Solution::can_make_subsequence("az".to_string(), "bzy".to_string()),
            true
        );
        assert_eq!(
            Solution::can_make_subsequence("qo".to_string(), "npnmq".to_string()),
            false
        );
        assert_eq!(
            Solution::can_make_subsequence("cat".to_string(), "chat".to_string()),
            true
        );
        assert_eq!(
            Solution::can_make_subsequence("plane".to_string(), "apple".to_string()),
            false
        );
    }
}

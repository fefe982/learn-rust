// https://leetcode.com/problems/count-residue-prefixes/
// 3803. Count Residue Prefixes
pub struct Solution;
impl Solution {
    pub fn residue_prefixes(s: String) -> i32 {
        let mut cnt = [0; 26];
        let mut ans = 0;
        let mut cc = 0;
        for (i, c) in s.chars().enumerate() {
            cnt[(c as u8 - b'a') as usize] += 1;
            if cnt[(c as u8 - b'a') as usize] == 1 {
                cc += 1;
            }
            if cc == (i + 1) % 3 {
                ans += 1;
            }
            if cc > 2 {
                break;
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_residue_prefixes() {
        assert_eq!(Solution::residue_prefixes("abc".to_string()), 2);
        assert_eq!(Solution::residue_prefixes("dd".to_string()), 1);
        assert_eq!(Solution::residue_prefixes("bob".to_string()), 2);
    }
}

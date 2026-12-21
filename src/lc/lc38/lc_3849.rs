// https://leetcode.com/problems/maximum-bitwise-xor-after-rearrangement/
// 3849. Maximum Bitwise XOR After Rearrangement
pub struct Solution;
impl Solution {
    pub fn maximum_xor(s: String, t: String) -> String {
        let mut mt = [0, 0];
        for c in t.chars() {
            if c == '0' {
                mt[0] += 1;
            } else {
                mt[1] += 1;
            }
        }
        let mut r = "".to_string();
        for c in s.chars() {
            if c == '0' {
                if mt[1] > 0 {
                    mt[1] -= 1;
                    r.push('1');
                } else {
                    mt[0] -= 1;
                    r.push('0');
                }
            } else {
                if mt[0] > 0 {
                    mt[0] -= 1;
                    r.push('1');
                } else {
                    mt[1] -= 1;
                    r.push('0');
                }
            }
        }
        r
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maximum_xor() {
        assert_eq!(
            Solution::maximum_xor("101".to_string(), "011".to_string()),
            "110".to_string()
        );
        assert_eq!(
            Solution::maximum_xor("0110".to_string(), "1110".to_string()),
            "1101".to_string()
        );
        assert_eq!(
            Solution::maximum_xor("0101".to_string(), "1001".to_string()),
            "1111".to_string()
        );
    }
}

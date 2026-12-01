// https://leetcode.com/problems/smallest-all-ones-multiple/
// 3790. Smallest All-ones Multiple
pub struct Solution;
impl Solution {
    pub fn min_all_one_multiple(k: i32) -> i32 {
        if k % 2 == 0 || k % 5 == 0 {
            return -1;
        }
        let mut ans = 1;
        let mut remainder = 1 % k;
        while remainder != 0 {
            ans += 1;
            remainder = (remainder * 10 + 1) % k;
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_all_one_multiple() {
        assert_eq!(Solution::min_all_one_multiple(3), 3);
        assert_eq!(Solution::min_all_one_multiple(7), 6);
        assert_eq!(Solution::min_all_one_multiple(2), -1);
    }
}

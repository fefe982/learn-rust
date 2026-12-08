// https://leetcode.com/problems/number-of-alternating-xor-partitions/
// 3811. Number of Alternating XOR Partitions
pub struct Solution;
impl Solution {
    pub fn alternating_xor(nums: Vec<i32>, target1: i32, target2: i32) -> i32 {
        let s = [0, target1, target1 ^ target2, target2];
        let mut dp = vec![0; 4];
        dp[0] = 1;
        let mut xor = 0;
        const MOD: i64 = 1_000_000_007;
        for i in 0..nums.len() {
            let n = nums[i];
            xor ^= n;
            if i == nums.len() - 1 {
                let mut t = 0;
                for i in 0..4 {
                    if xor == s[i] {
                        t = (t + dp[(i + 3) % 4]) % MOD;
                    }
                }
                return t as i32;
            }
            let mut next = dp.clone();
            for i in 0..4 {
                if xor == s[i] {
                    next[i] = (next[i] + dp[(i + 3) % 4]) % MOD;
                }
            }
            dp = next;
        }
        0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternating_xor() {
        assert_eq!(Solution::alternating_xor(vec![2, 3, 1, 4], 1, 5), 1);
        assert_eq!(Solution::alternating_xor(vec![1, 0, 0], 1, 0), 3);
        assert_eq!(Solution::alternating_xor(vec![7], 1, 7), 0);
    }
}

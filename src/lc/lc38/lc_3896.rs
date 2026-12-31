// https://leetcode.com/problems/minimum-operations-to-transform-array-into-alternating-prime/
// 3896. Minimum Operations to Transform Array into Alternating Prime
pub struct Solution;
impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i32 {
        static PRIME: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
        let prime = PRIME.get_or_init(|| {
            let mut prime = vec![true; 100004];
            prime[0] = false;
            prime[1] = false;
            for i in 2..316 {
                if prime[i] {
                    for j in (i * i..100004).step_by(i) {
                        prime[j] = false;
                    }
                }
            }
            prime
        });
        let mut res = 0;
        for i in 0..nums.len() {
            let mut j = nums[i] as usize;
            if i % 2 == 0 {
                while !prime[j] {
                    j += 1;
                    res += 1;
                }
            } else {
                while prime[j] {
                    j += 1;
                    res += 1;
                }
            }
        }
        res
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_operations() {
        assert_eq!(Solution::min_operations(vec![1, 2, 3, 4]), 3);
        assert_eq!(Solution::min_operations(vec![5, 6, 7, 8]), 0);
        assert_eq!(Solution::min_operations(vec![4, 4]), 1);
    }
}

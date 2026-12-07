// https://leetcode.com/problems/number-of-centered-subarrays/
// 3804. Number of Centered Subarrays
pub struct Solution;
impl Solution {
    pub fn centered_subarrays(nums: Vec<i32>) -> i32 {
        let mut ans = 0;
        for i in 0..nums.len() {
            let mut sum = 0;
            let mut set = std::collections::HashSet::new();
            for j in i..nums.len() {
                sum += nums[j];
                set.insert(nums[j]);
                if set.contains(&sum) {
                    ans += 1;
                }
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn centered_subarrays() {
        assert_eq!(Solution::centered_subarrays(vec![-1, 1, 0]), 5);
        assert_eq!(Solution::centered_subarrays(vec![2, -3]), 2);
    }
}

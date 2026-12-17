// https://leetcode.com/problems/house-robber-v/
// 3840. House Robber V
pub struct Solution;
impl Solution {
    pub fn rob(nums: Vec<i32>, colors: Vec<i32>) -> i64 {
        let mut with = nums[0] as i64;
        let mut without = 0;
        for i in 1..nums.len() {
            if colors[i] == colors[i - 1] {
                let tmp = with;
                with = without + nums[i] as i64;
                without = tmp.max(without);
            } else {
                let m = with.max(without);
                with = m + nums[i] as i64;
                without = m;
            }
        }
        with.max(without)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rob() {
        assert_eq!(Solution::rob(vec![1, 4, 3, 5], vec![1, 1, 2, 2]), 9);
        assert_eq!(Solution::rob(vec![3, 1, 2, 4], vec![2, 3, 2, 2]), 8);
        assert_eq!(Solution::rob(vec![10, 1, 3, 9], vec![1, 1, 1, 2]), 22);
    }
}

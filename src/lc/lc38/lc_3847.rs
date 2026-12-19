// https://leetcode.com/problems/find-the-score-difference-in-a-game/
// 3847. Find the Score Difference in a Game
pub struct Solution;
impl Solution {
    pub fn score_difference(nums: Vec<i32>) -> i32 {
        let mut diff = 0;
        let mut m = 1;
        for i in 0..nums.len() {
            if i % 6 == 5 {
                m *= -1;
            }
            if nums[i] % 2 == 1 {
                m *= -1;
            }
            diff += m * nums[i];
        }
        diff
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_difference() {
        assert_eq!(Solution::score_difference(vec![1, 2, 3]), 0);
        assert_eq!(Solution::score_difference(vec![2, 4, 2, 1, 2, 1]), 4);
        assert_eq!(Solution::score_difference(vec![1]), -1);
    }
}

// https://leetcode.com/problems/minimum-deletion-cost-to-make-all-characters-equal/
// 3784. Minimum Deletion Cost to Make All Characters Equal
pub struct Solution;
impl Solution {
    pub fn min_cost(s: String, cost: Vec<i32>) -> i64 {
        let mut sum = 0;
        let mut sc = vec![0; 26];
        for (c, cc) in s.chars().zip(cost) {
            sum += cc as i64;
            sc[c as usize - 'a' as usize] += cc as i64;
        }
        sum - sc.iter().max().unwrap()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_cost() {
        assert_eq!(Solution::min_cost("aabaac".to_string(), vec![1, 2, 3, 4, 1, 10]), 11);
        assert_eq!(Solution::min_cost("abc".to_string(), vec![10, 5, 8]), 13);
        assert_eq!(Solution::min_cost("zzzzz".to_string(), vec![67, 67, 67, 67, 67]), 13);
    }
}

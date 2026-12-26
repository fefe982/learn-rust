// https://leetcode.com/problems/minimum-cost-to-equalize-arrays-using-swaps/
// 3868. Minimum Cost to Equalize Arrays Using Swaps
pub struct Solution;
impl Solution {
    pub fn min_cost(nums1: Vec<i32>, nums2: Vec<i32>) -> i32 {
        let mut cnt1: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
        let mut cnt2: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
        let mut cnt12: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
        for i in 0..nums1.len() {
            *cnt1.entry(nums1[i]).or_insert(0) += 1;
            *cnt2.entry(nums2[i]).or_insert(0) += 1;
            *cnt12.entry(nums1[i]).or_insert(0) += 1;
            *cnt12.entry(nums2[i]).or_insert(0) += 1;
        }
        let mut c = 0;
        for (k, v) in cnt12 {
            if v % 2 != 0 {
                return -1;
            }
            c += (cnt1.get(&k).cloned().unwrap_or(0) - cnt2.get(&k).cloned().unwrap_or(0)).abs();
        }
        c / 4
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_cost() {
        assert_eq!(Solution::min_cost(vec![10, 20], vec![20, 10]), 0);
        assert_eq!(Solution::min_cost(vec![10, 10], vec![20, 20]), 1);
        assert_eq!(Solution::min_cost(vec![10, 20], vec![30, 40]), -1);
    }
}

// https://leetcode.cn/problems/smallest-pair-with-different-frequencies/
// 3852. Smallest Pair With Different Frequencies
pub struct Solution;
impl Solution {
    pub fn min_distinct_freq_pair(nums: Vec<i32>) -> Vec<i32> {
        let mut freq = std::collections::BTreeMap::new();
        for &num in &nums {
            *freq.entry(num).or_insert(0) += 1;
        }
        let (&min, &minf) = freq.iter().next().unwrap();
        let mut miny = i32::MAX;
        for (&k, &v) in &freq {
            if v != minf {
                miny = miny.min(k);
            }
        }
        if miny == i32::MAX {
            return vec![-1, -1];
        }
        vec![min, miny]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_distinct_freq_pair() {
        assert_eq!(Solution::min_distinct_freq_pair(vec![1, 1, 2, 2, 3, 4]), vec![1, 3]);
        assert_eq!(Solution::min_distinct_freq_pair(vec![1, 5]), vec![-1, -1]);
        assert_eq!(Solution::min_distinct_freq_pair(vec![7]), vec![-1, -1]);
    }
}

// https://leetcode.com/problems/first-element-with-unique-frequency/
// 3843. First Element with Unique Frequency
pub struct Solution;
impl Solution {
    pub fn first_unique_freq(nums: Vec<i32>) -> i32 {
        let mut freq = std::collections::HashMap::new();
        for &n in &nums {
            *freq.entry(n).or_insert(0) += 1;
        }
        let mut freq_freq = std::collections::HashMap::new();
        for (_, f) in &freq {
            *freq_freq.entry(f).or_insert(0) += 1;
        }
        for n in nums {
            if freq_freq[&freq[&n]] == 1 {
                return n;
            }
        }
        -1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_unique_freq() {
        assert_eq!(Solution::first_unique_freq(vec![20, 10, 30, 30]), 30);
        assert_eq!(Solution::first_unique_freq(vec![20, 20, 10, 30, 30, 30]), 20);
        assert_eq!(Solution::first_unique_freq(vec![10, 10, 20, 20]), -1);
    }
}

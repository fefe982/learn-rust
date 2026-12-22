// https://leetcode.com/problems/minimum-operations-to-make-array-parity-alternating/
// 3854. Minimum Operations to Make Array Parity Alternating
pub struct Solution;
impl Solution {
    pub fn make_parity_alternating(nums: Vec<i32>) -> Vec<i32> {
        let mut c = [0, 0];
        for i in [0, 1] {
            for j in 0..nums.len() {
                if (nums[j].abs() + j as i32) % 2 != i as i32 {
                    c[i] += 1;
                }
            }
        }
        let minc = c[0].min(c[1]);
        let mut minr = i32::MAX;
        for i in [0, 1] {
            if c[i] != minc {
                continue;
            }
            let mut l = vec![];
            let mut cnt = Vec::with_capacity(nums.len());
            for j in 0..nums.len() {
                if (nums[j].abs() + j as i32) % 2 != i as i32 {
                    l.push((nums[j] - 1, j));
                    l.push((nums[j] + 1, j));
                    cnt.push(2);
                } else {
                    l.push((nums[j], j));
                    cnt.push(1);
                }
            }
            l.sort();
            let mut r = l.len() - 1;
            while cnt[l[r].1] > 1 {
                cnt[l[r].1] -= 1;
                r -= 1;
            }
            let mut rng = l[r].0 - l[0].0;
            for i in 0..l.len() {
                rng = rng.min(l[r].0 - l[i].0);
                cnt[l[i].1] -= 1;
                while cnt[l[i].1] == 0 && r + 1 < l.len() {
                    r += 1;
                    cnt[l[r].1] += 1;
                }
                if cnt[l[i].1] == 0 {
                    break;
                }
            }
            minr = minr.min(rng);
        }
        vec![minc, minr]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn make_parity_alternating() {
        assert_eq!(Solution::make_parity_alternating(vec![-10, -6]), vec![1, 3]);
        assert_eq!(Solution::make_parity_alternating(vec![-7]), vec![0, 0]);
        assert_eq!(Solution::make_parity_alternating(vec![-2, -3, 1, 4]), vec![2, 6]);
        assert_eq!(Solution::make_parity_alternating(vec![0, 2, -2]), vec![1, 3]);
        assert_eq!(Solution::make_parity_alternating(vec![7]), vec![0, 0]);
    }
}

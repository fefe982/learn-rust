// https://leetcode.com/problems/sum-of-subarray-extremum-ratios-ii/
// 4147. Sum of Subarray Extremum Ratios II
pub struct Solution;
impl Solution {
    fn count(
        nums: &Vec<i32>,
        l: usize,
        r: usize,
        rmax: &mut Vec<i32>,
        rmin: &mut Vec<i32>,
        pmax: &mut Vec<f64>,
        pinv: &mut Vec<f64>,
        prat: &mut Vec<f64>,
    ) -> f64 {
        if l + 1 == r {
            return 1.0;
        }
        let m = (l + r) / 2;
        let mut ans = Solution::count(nums, l, m, rmax, rmin, pmax, pinv, prat)
            + Solution::count(nums, m, r, rmax, rmin, pmax, pinv, prat);
        rmax[m] = nums[m];
        rmin[m] = nums[m];
        pmax[m - 1] = 0.0;
        pinv[m - 1] = 0.0;
        prat[m - 1] = 0.0;
        for j in m..r {
            if j > m {
                rmax[j] = rmax[j - 1].max(nums[j]);
                rmin[j] = rmin[j - 1].min(nums[j]);
            }
            pmax[j] = pmax[j - 1] + rmax[j] as f64;
            pinv[j] = pinv[j - 1] + 1.0 / rmin[j] as f64;
            prat[j] = prat[j - 1] + rmax[j] as f64 / rmin[j] as f64;
        }
        let mut p = m - 1;
        let mut q = m - 1;
        let mut lmax = nums[p];
        let mut lmin = nums[p];
        for i in (l..m).rev() {
            if i < m - 1 {
                lmax = lmax.max(nums[i]);
                lmin = lmin.min(nums[i]);
            }
            while p + 1 < r && rmax[p + 1] <= lmax {
                p += 1;
            }
            while q + 1 < r && rmin[q + 1] >= lmin {
                q += 1;
            }
            let low = p.min(q);
            let high = p.max(q);
            ans += (low + 1 - m) as f64 * (lmax as f64 / lmin as f64);
            ans += prat[r - 1] - prat[high];
            if p > q {
                ans += lmax as f64 * (pinv[p] - pinv[q]);
            } else {
                ans += (pmax[q] - pmax[p]) / lmin as f64;
            }
        }
        ans
    }
    pub fn extremum_ratio_sum(nums: Vec<i32>) -> f64 {
        let n = nums.len();
        Solution::count(
            &nums,
            0,
            n,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0.0; n],
            &mut vec![0.0; n],
            &mut vec![0.0; n],
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use assert_approx_eq::assert_approx_eq;
    #[test]
    fn extremum_ratio_sum() {
        assert_approx_eq!(Solution::extremum_ratio_sum(vec![1, 3, 2]), 10.5, 1e-5);
        assert_approx_eq!(Solution::extremum_ratio_sum(vec![3, 7]), 4.33333, 1e-5);
        assert_approx_eq!(Solution::extremum_ratio_sum(vec![6, 6, 6, 6, 6]), 15.0, 1e-5);
    }
}

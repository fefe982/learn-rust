// https://leetcode.com/problems/first-bad-version/
// 278. First Bad Version
pub struct Solution;
// The API isBadVersion is defined for you.
// isBadVersion(version:i32)-> bool;
// to call it use self.isBadVersion(version)

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        if self.isBadVersion(1) {
            return 1;
        }
        let mut l = 1;
        let mut h = n;
        while l + 1 < h {
            let m = l + (h - l) / 2;
            if self.isBadVersion(m) {
                h = m;
            } else {
                l = m;
            }
        }
        h
    }
}

thread_local! {
    static BAD_VERSION: std::cell::Cell<i32> = std::cell::Cell::new(1);
    static API_CALLS: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

impl Solution {
    #[allow(non_snake_case)]
    fn isBadVersion(&self, version: i32) -> bool {
        API_CALLS.with(|calls| calls.set(calls.get() + 1));
        BAD_VERSION.with(|bad_version| version >= bad_version.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_first_bad_version(n: i32, bad: i32) -> (i32, usize) {
        BAD_VERSION.with(|bad_version| bad_version.set(bad));
        API_CALLS.with(|calls| calls.set(0));
        let result = Solution.first_bad_version(n);
        let calls = API_CALLS.with(std::cell::Cell::get);
        (result, calls)
    }

    #[test]
    fn handles_single_version_and_first_version_as_bad() {
        assert_eq!(find_first_bad_version(5, 4).0, 4);
        assert_eq!(find_first_bad_version(1, 1).0, 1);
    }
}

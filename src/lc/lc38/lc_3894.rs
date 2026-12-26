// https://leetcode.com/problems/traffic-signal-color/
// 3894. Traffic Signal Color
pub struct Solution;
impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            "Green".to_string()
        } else if timer == 30 {
            "Orange".to_string()
        } else if timer > 30 && timer <= 90 {
            "Red".to_string()
        } else {
            "Invalid".to_string()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traffic_signal() {
        assert_eq!(Solution::traffic_signal(60), "Red".to_string());
        assert_eq!(Solution::traffic_signal(5), "Invalid".to_string());
    }
}

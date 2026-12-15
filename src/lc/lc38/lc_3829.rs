// https://leetcode.com/problems/design-ride-sharing-system/
// 3829. Design Ride Sharing System
pub struct RideSharingSystem {
    rider: std::collections::VecDeque<i32>,
    driver: std::collections::VecDeque<i32>,
    cancelled: std::collections::HashSet<i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl RideSharingSystem {
    pub fn new() -> Self {
        Self {
            rider: std::collections::VecDeque::new(),
            driver: std::collections::VecDeque::new(),
            cancelled: std::collections::HashSet::new(),
        }
    }

    pub fn add_rider(&mut self, rider_id: i32) {
        self.rider.push_back(rider_id);
        self.cancelled.remove(&rider_id);
    }

    pub fn add_driver(&mut self, driver_id: i32) {
        self.driver.push_back(driver_id);
    }

    pub fn match_driver_with_rider(&mut self) -> Vec<i32> {
        while let Some(&rider) = self.rider.front() {
            if self.cancelled.remove(&rider) {
                self.rider.pop_front();
                continue;
            } else {
                break;
            }
        }
        if !self.driver.is_empty() && !self.rider.is_empty() {
            return vec![self.driver.pop_front().unwrap(), self.rider.pop_front().unwrap()];
        }
        vec![-1, -1]
    }

    pub fn cancel_rider(&mut self, rider_id: i32) {
        self.cancelled.insert(rider_id);
    }
}

/**
 * Your RideSharingSystem object will be instantiated and called as such:
 * let obj = RideSharingSystem::new();
 * obj.add_rider(riderId);
 * obj.add_driver(driverId);
 * let ret_3: Vec<i32> = obj.match_driver_with_rider();
 * obj.cancel_rider(riderId);
 */
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_3829() {
        let mut obj = RideSharingSystem::new();
        obj.add_rider(3);
        obj.add_driver(2);
        obj.add_rider(1);
        assert_eq!(obj.match_driver_with_rider(), [2, 3]);
        obj.add_driver(5);
        obj.cancel_rider(3);
        assert_eq!(obj.match_driver_with_rider(), [5, 1]);
        assert_eq!(obj.match_driver_with_rider(), [-1, -1]);
    }
}

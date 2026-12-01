impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {

        fn check(n: i32) -> bool {
            if n <= 0 {
                return false;
            } 
            if n == 1 {
                return true;
            }

            if n%2==0 {
                check(n/2)
            }
            else {false}
        }

        check(n)

    }
}

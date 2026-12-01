impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {
        
        // if n<=0 {return false;}

        // let mut count = 0;
        // let mut number = n;

        // for _ in 0..32 {
        //     count += number & 1;
        //     number = number >> 1;
        // }

        // return count==1;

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

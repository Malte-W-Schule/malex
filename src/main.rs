

use macroquad::prelude::*;


// i (int)
// f (float)
// u (unsinged int)

/// # Main
///
/// # Du stinkst
fn main() {
    println!("KILL YOURSELF!");
    int_add(534365432,5832);


}


// rechnen funktion schreiben um 2 int zu addieren

fn int_add(a: i32, b: i32) -> i32 {

    let tmp = a + b;
    println!("a+b = {tmp}");
    tmp

}

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Division durch Null!");
    }
    a / b
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn add_test_2_valid_numbers(){
        assert_eq!(int_add(2, 2), 4);
    }

    #[test]
    #[should_panic]
    fn test_divide_by_zero() {
        divide(10, 0); // Muss abstürzen -> Test ist grün
    }

}




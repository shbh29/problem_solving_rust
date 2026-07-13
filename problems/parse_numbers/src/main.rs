fn main() {
    println!("Enter comma separated numbers: ");
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
    match sum(&input) {
        Ok(sum) => println!("sum is: {sum}"),
        Err(e) => println!("Error parsing the input: {e}"),
    }
}

fn sum(csv: &str) -> Result<u32, std::num::ParseIntError> {
    let mut sum = 0;
    let mut cno = 0;
    for digit in csv.chars() {
        println!("digit: {digit}");
        if digit.is_numeric() {
            let no = digit.to_digit(10).unwrap();
            //println!("no: {no}");
            if (cno == 0) {
                cno = no;
            } else {
                cno = cno * 10 + no;
            }
        } else {
            if cno != 0 {
                //println!("cno: {cno}");
                sum += cno;
                cno = 0;
            }
        }
    }

    Ok(sum)
}

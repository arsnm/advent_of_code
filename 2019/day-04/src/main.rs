fn get_contents() -> (u64, u64) {
    (158136, 624574)
}

fn has_adj(password: u64) -> bool {
    if password < 10 {
        false
    } else {
        let shifted = password / 10;
        (password % 10 == shifted % 10) || has_adj(shifted)
    }
}

fn to_digits_array(mut n: u64) -> ([u8; 20], usize) {
    if n == 0 {
        return ([0; 20], 1);
    }

    let mut buf = [0u8; 20];
    let mut idx = 20;

    while n > 0 {
        idx -= 1;
        buf[idx] = (n % 10) as u8;
        n /= 10;
    }

    let len = 20 - idx;
    buf.copy_within(idx..20, 0);

    (buf, len)
}

fn from_digits_array(buf: &[u8; 20], len: usize) -> u64 {
    let mut number = 0u64;
    for &digit in &buf[..len] {
        number = number * 10 + digit as u64;
    }
    number
}

fn next_half_valid(current: u64) -> u64 {
    let (mut digits, len) = to_digits_array(current + 1);
    for i in 1..len {
        if digits[i] <= digits[i - 1] {
            let fill = digits[i - 1];
            for j in i..len {
                digits[j] = fill;
            }
            break;
        }
    }
    from_digits_array(&digits, len)
}

fn is_valid(password: u64) -> bool {
    let (digits, len) = to_digits_array(password);
    digits[..len].windows(2).all(|w| w[0] <= w[1]) && has_adj(password)
}

fn lvl_1() -> u64 {
    let (lowerb, upperb) = get_contents();
    let mut count = 0;
    let mut current = if is_valid(lowerb) {
        lowerb
    } else {
        next_half_valid(lowerb)
    };

    while current <= upperb {
        if has_adj(current) {
            count += 1;
        }
        current = next_half_valid(current);
    }
    count
}

fn lvl_2() -> u64 {
    let contents = get_contents();
    0
}

fn main() {
    println!("day-01:1 - Result: {}", lvl_1());
    println!("day-01:2 - Result: {}", lvl_2());
}

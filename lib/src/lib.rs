mod models;

const START_KEY: &str = "__START__";
const END_KEY: &str = "__END__";

pub fn generate(models: Vec<&str>, min_len: u32, max_len: u32, iterations: u32) -> Vec<&str> {
    // let x = dbg!(&models::kurapika::get("__START__"));
    let mut names = vec![];
    for _ in 1..=iterations {
        
        names.push("Lalala");
    }
    dbg!(names)
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = generate(vec![], 3, 8, 4);
        assert_eq!(result, vec![""]);
    }
}

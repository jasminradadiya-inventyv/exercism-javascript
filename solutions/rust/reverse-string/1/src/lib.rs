pub fn reverse(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    let mut l = 0;
    let mut r = chars.len().saturating_sub(1);
    while l<r{
        chars.swap(l, r);  
        l+=1;
        r-=1;
    }
    let ans = chars.into_iter().collect();
    println!("ans:{}",ans);
    ans
}

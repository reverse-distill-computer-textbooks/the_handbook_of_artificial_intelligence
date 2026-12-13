//! Bottom-up chart recognition of nonempty a^n b^n.
const A:u8=1;
const B:u8=2;
const S:u8=4;
const X:u8=8;
const RULES:[(u8,u8,u8);3]=[(A,B,S),(A,X,S),(S,B,X)];

fn accepts(word:&[u8])->bool {
    let n=word.len();
    if n==0{return false;}
    let mut chart=vec![vec![0;n+1];n];
    for (i,&ch) in word.iter().enumerate(){
        chart[i][i+1]=match ch {b'a'=>A,b'b'=>B,_=>0};
    }
    for size in 2..=n {for i in 0..=n-size {
        let j=i+size;
        for k in i+1..j {for (l,r,p) in RULES {
            if chart[i][k]&l!=0 && chart[k][j]&r!=0 {chart[i][j]|=p;}
        }}
    }}
    chart[0][n]&S!=0
}

fn check()->usize {
    let mut count=0;
    for n in 0..=10 {for mask in 0..1<<n {
        let w:Vec<_>=(0..n).map(|j|if mask>>j&1!=0{b'b'}else{b'a'}).collect();
        let expect=n>0&&n%2==0&&w.iter().enumerate().all(|(j,&ch)|ch==if j<n/2{b'a'}else{b'b'});
        assert_eq!(accepts(&w),expect);
        count+=1;
    }}
    assert!(!accepts(b"aa?bbb"));
    count
}

fn main(){
    println!("checked {} strings",check());
    println!("aaabbb: {}; aababb: {}",accepts(b"aaabbb"),accepts(b"aababb"));
}

#[test]
fn exhaustive_short_words(){assert_eq!(check(),2047);}

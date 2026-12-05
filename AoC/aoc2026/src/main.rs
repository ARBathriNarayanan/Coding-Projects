use std::fs;
use std::collections::HashSet;

#[derive(Clone, Copy,Debug)]
enum Button{
    Append(u128),
    Multiply(u128),
    Divide(u128),
    Bksp,
    Replace(u128,u128),
    Octal
    }

fn main() {
    let data = fs::read_to_string("inputs/day05.txt") .expect("Error");
    //println!("{:#?}",data);
    let mut button:Vec<Button>=vec![];
    for bstr in data.split_whitespace(){
        let s=bstr.trim_matches(['[',']']);
        if s.chars().next().unwrap().is_ascii_digit(){
            if s.contains("->"){
            let (a,b)=s.split_once("->").unwrap();
            let a:u128=a.parse().unwrap();
            let b:u128=b.parse().unwrap();
            button.push(Button::Replace(a,b))
            }
            else{
            let a=s.parse().unwrap();
            button.push(Button::Append(a))
            }
        }
        else{
            match s{
            "oct"=>button.push(Button::Octal),
            "bksp"=>button.push(Button::Bksp),
            _=>{ if s.starts_with('*'){
                    let a:u128=s.trim_matches(['*']).parse().unwrap();
                    button.push(Button::Multiply(a));
                    }
                else {
                let a:u128=s.trim_matches(['/']).parse().unwrap();
                button.push(Button::Divide(a));
                }
                
            }
        
        }
    }
}
println!("{:#?}", button);

let mut nos:HashSet<u128> = HashSet::new();
let mut cur:HashSet<u128> = HashSet::new();
cur.insert(0);

for i in 1..=3{
    let mut next:HashSet<u128>=HashSet::new();
    for &n in &cur{
        for &but in &button{
            let r=apply(n,but);
            next.insert(r);
            nos.insert(r);
        }
    }
    cur=next
}
let ans1:u128=nos.iter().sum();
println!("{}",ans1);


let mut nos:HashSet<u128> = HashSet::new();
let mut cur:HashSet<u128> = HashSet::new();
cur.insert(0);

loop{
let mut ch = false;
let mut next:HashSet<u128>=HashSet::new();
    for &n in &cur{
        for &but in &button{
            let r=apply(n,but);
            let r=if r>9999 {n} else {r};
            if !nos.contains(&r) {
            ch = true;
            }
            if nos.insert(r){ch=true;}
            next.insert(r);
        }
    }
    cur=next;
    if !ch{break;}
}
let ans2:u128=nos.iter().sum();
println!("{}",ans2)
}


fn append(n:u128,a:u128)->u128{
n*10+a
}

fn multiply(n:u128,a:u128)->u128{
n*a
}

fn divide(n:u128,a:u128)->u128{
n/a
}

fn bksp(n:u128)->u128{
n/10
}

fn replace(n:u128,a:u128,b:u128)->u128{
let mut s=n.to_string();
let sa=a.to_string();
let sb=b.to_string();
s=s.replace(&sa,&sb);
let nn:u128=s.parse().unwrap();
return nn;
}

fn octal(n:u128) -> u128{
format!("{:o}",n).parse().unwrap()
}

fn apply(n:u128,button:Button)->u128{
    match button{
    Button::Append(a)=>append(n,a),
    Button::Multiply(a)=>multiply(n,a), 
    Button::Divide(a)=>divide(n,a),
    Button::Bksp=>bksp(n),
    Button::Octal=>octal(n),
    Button::Replace(a,b)=>replace(n,a,b)
    }
}


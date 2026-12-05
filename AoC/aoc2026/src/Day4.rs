use std::fs;

fn main() {
    let data = fs::read_to_string("inputs/day04.txt") .expect("Error");
    //println!("{:#?}",data);
    let mut ins=0;
    for l in data.lines(){
    let ln=l.len();
    for p in 1..=ln{
        let mut v=true;
        let mut grps:Vec<Option<char>>=vec![None;p];
        for (i,ch) in l.chars().enumerate(){
            let ig = i % p;
            if ch == '?'{continue;}
                match grps[ig]{
                    None => grps[ig] = Some(ch),
                    Some(och) => {if och != ch{v=false;}},
                }
            }
        if v==false{continue;}
        if v==true{
            ins=ins+p;
            //println!("{}",p);
            break;}
        }
    }
    println!("{}",ins);
    let bc: String=data.lines().collect();
    let lnbc=bc.len();
    for p in 1..=lnbc{
        let mut v=true;
        let mut grps:Vec<Option<char>>=vec![None;p];
        for (i,ch) in bc.chars().enumerate(){
            let ig = i % p;
            if ch == '?'{continue;}
                match grps[ig]{
                    None => grps[ig] = Some(ch),
                    Some(och) => {if och != ch{v=false; break;}},
                }
            }
        if v==false{continue;}
        if v==true{
            println!("{}",p);
            break;}
        }
    
    }



use std::fs;

fn main() {
    let data = fs::read_to_string("inputs/day01.txt") .expect("Error");
   //println!("{}",data);
    let mut count = [0u32;1000];
    for l in data.lines()
    {
        let n: usize = l.parse().expect("Error");
        count[n]+=1;
    }
    //println!("{:#?}",count.iter().max());
    let mut p:Vec<(usize,u32)>=count.iter().enumerate().filter(|&(_, &frequency)| frequency > 0).map(|(id, &frequency)| (id, frequency)).collect();
     p.sort_unstable_by(|a,b|b.1.cmp(&a.1));
     //println!("{:#?}",p);
     let mul1: Vec<usize> = p.iter().take(3).map(|p| p.0).collect();
     //println!("{:#?}",mul);
     let mut ans1=1usize;
     for i in &mul1{ans1=ans1*i};
     println!("{}",ans1);
     let mul2: Vec<usize> = p.iter().rev().take(3).map(|p| p.0).collect();
     //println!("{:#?}",mul);
     let mut ans2=1usize;
     for i in &mul2{ans2=ans2*i};
     println!("{}",ans2);

}

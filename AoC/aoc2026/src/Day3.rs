use std::fs;

fn main() {
    let data = fs::read_to_string("inputs/day03.txt") .expect("Error");
    //println!("{:#?}",data);
    let l=data.lines().count();
    let c=data.lines().next().unwrap().chars().count();
    let mut f=vec![vec![0isize;c];l];
    let mut i=0;
    let mut j=0;
    for line in data.lines(){
        for ch in line.chars(){
        f[i][j]=match ch{
        '#' => 1isize,
        '.' => 0isize,
         _ => panic!("Error")
        };
        j=j+1;
        };
        j=0;
        i=i+1;
    };
   //println!("{:#?}",f);

   let mut sq=0;
   let mut sqd=0;
   for i in 0..l{
    for j in 0..c{
    if f[i][j]==1{
       let maxk = (l-1-i).min(c-1-j);
        for k in 1..=maxk{
                if f[i+k][j] == 1 && f[i+k][j+k] == 1 && f[i][j+k] ==1{
                sq=sq+1
                };
            };
            for dr in -(l as isize)..=(l as isize){
                for dc in -(c as isize)..=(c as isize){
                    let r1 = i as isize + dr;
                    let c1 = j as isize + dc;
                    let r2 = i as isize - dc;
                    let c2 = j as isize + dr;
                    let r3 = i as isize + dr - dc;
                    let c3 = j as isize + dc + dr; 
                    if r1 < 0 || r1 >= l as isize {continue;}
                    if c1 < 0 || c1 >= c as isize {continue;}
                    if r2 < 0 || r2 >= l as isize {continue;}
                    if c2 < 0 || c2 >= c as isize {continue;}
                    if r3 < 0 || r3 >= l as isize {continue;}
                    if c3 < 0 || c3 >= c as isize {continue;}
                    if dr == 0 && dc == 0 as isize {continue;}
                    if dr < 0 || (dr == 0  && dc <=0) {continue;}
                    if ((i as isize,j as isize)<(r1,c1) && (i as isize,j as isize)<(r2,c2) && (i as isize,j as isize)<(r3,c3)) {continue;}
                    if f[r1 as usize][c1 as usize] == 1 && f[r2 as usize][c2 as usize] ==1 && f[r3 as usize][c3 as usize] ==1 {sqd=sqd+1;} 
                    };
                };
        };
    };
   };
   println!("{}",sq);
   println!("{}",sqd);
}


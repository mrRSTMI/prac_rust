fn main(){
    // let st1: &str = "hello";
    // let mut  st2 = String::from("hello");
    // println!("st1: {}, st2: {}", st1, st2);
    // let mut  slice_st2: &str = &st2[0..5];
    // println!("slice_st2: {}",slice_st2);
    // slice_st2.push_str(" word");
    // println!("slice_st2 push: {}", slice_st2);
    // st2.push_str(" word");
    // println!("st2: {}",st2);

    // let st2_moved = st2;
    // println!("st2_moved: {}", st2_moved);
    ownership_and_brow();
}

fn ownership_and_brow(){

    let name = String::from("Ali");
    println!("name ownership: {}",name);

    // for moving ownershiping in rust :
    let mut name2 = name;  
    println!("name 2 meved ownership: {}", name2);



    // brow --immutable brow
    let name3_ref = &name2;
    println!("name3_ref: {}", name3_ref);

    // brow --mut brow

    let name3_ref_mu = &mut name2;
    name3_ref_mu.push_str(" i love you my dear !!!");
    println!("name3_ref_mu: {}", name3_ref_mu);

}
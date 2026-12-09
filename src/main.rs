use std::{collections::{HashMap, HashSet}, env, f32::consts::PI, fs::File, io::{BufRead, BufReader, Read}};




fn main() {


    let  map:HashSet<i32>=HashSet::from([20,9,80,6,6]);

    let  map3:HashSet<i32>=HashSet::from([100]);



    let  map2=HashMap::from([(2,20),(3,40),(4,78)]);

    let x:HashSet<&i32>=map.union(&map3).collect();

    dbg!(map3);


}

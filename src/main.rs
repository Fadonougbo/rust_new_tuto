use std::env;





fn main() {

     let args:Vec<String>=env::args().collect();
     
     let mut case_insensitive:bool=false;

     //Recupere le dernier argumenet
     let last_arg=args.get(args.len() -1).unwrap();

     if  last_arg == "-i" {
          case_insensitive=true;
     }

     //Recupere le mot rechercher
     //Le mot est a la position 1 car a la position 0 nous avont le nom du fichier
     let search_word= args.get(1);

     let mut  file_name:Vec<&str>=Vec::new();

     for (key,arg) in args.iter().enumerate() {

          if key >1 && key < args.len() -1 {
               file_name.push(arg);
          }

     }

     //Gere le cas ou les donnée ne son pas juste (validation)

     // Si case_sensitive==false on doit toujour prendre tous les fichier

     dbg!(last_arg,search_word,file_name,case_insensitive);


}

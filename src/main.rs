use std::{collections::HashMap, env, f32::consts::PI, fs::File, io::{BufRead, BufReader, Read}};




fn main() {



    let mut map:HashMap<String,i32>=HashMap::new();

    let  sentences:String=String::from("l'utilisation des reference signifie je ne veux pas prendre ta valeur je veux juste l'emprunter");


    for sentence in sentences.split_whitespace() {

        let count=map.entry(sentence.to_lowercase()).or_insert(0);

          *count +=1;


          let mut u=8;

          let y=&mut u ;


          // let z= y + 9;

          *y += 20;

          dbg!(y);

          // let key=sentence.to_lowercase();

          // let key_existe=map.contains_key(&key);

          // if  key_existe {

          //      let value=map.get(&key).unwrap();

          //      map.insert(key, value+1);

          // }else {
          //      map.entry(key).or_insert(1);
          // }


          // let value=map.get(&key).unwrap_or(&0);

          //  map.insert(key, value+1);


          // let count=

          // *count +=1;

    }

          //   dbg!(map);


     // dbg!(&name.);

     
     // let args:Vec<String>=env::args().collect();


     // // dbg!(yy);
     
     // let mut case_insensitive:bool=false;

     // //Recupere le dernier argumenet
     // let last_arg=args.get(args.len() -1).unwrap();

     // if args.len() <3  {
     //      panic!("You must enter the search term and a file");
     // }

     // if  last_arg == "-i" {
     //      case_insensitive=true;
     // }

     // //Recupere le mot rechercher
     // //Le mot est a la position 1 car a la position 0 nous avont le nom du fichier
     // let search_word= args.get(1);

     // let mut  files:Vec<&str>=Vec::new();

     // for (key,arg) in args.iter().enumerate() {
          
     //      //La limit depend de si le flag -i existe ou pas
     //      let limit= if case_insensitive { args.len() -1 } else {  args.len() };
 
     //      if key >1 && key < limit {
     //           files.push(arg);
     //      }

     // }
     

     // //JE met chaque contenu des fichiers dans le map prefixer par le nom du fichier
     // let mut file_contents:HashMap<&str,String>=HashMap::new();

     // //Pour chaque file name je recupere le contenu du fichier
     // for file_name in files {

        
          
     //      let _=match File::open(file_name) {

     //          Ok(mut file)=>{

     //                let  mut content=String::new();

     //                let _=file.read_to_string(&mut content);

     //                file_contents.insert(file_name, content);
                    
     //          },

     //          Err(_)=>{}

     //      };

     // }



     // // let col:Vec<&str>=file_content.split("\n").collect();

     // // let  mut v:Vec<&str>=Vec::new();

     // // for lin in col  {
         
     // //     if lin.contains(search_word.unwrap()) {
     // //           let _=v.push(lin);
     // //     }

     // // }

     // let  mut result:HashMap<&str,Vec<&str>>=HashMap::new();

     // for (key,sentence) in  file_contents.iter() {
          
     //      //Explode le texte contenu dans le fichier par \n
     //      //Pour chaque ligne je verifie si il contient le mot rechercher
     //      let split_sentence:Vec<&str>=sentence.split("\n").collect();

     //      //Le mot rechercher
     //      let word=search_word.unwrap();

     //      // Pour chaque fichier si un nom est trouver alors je le met dans le vecteur
     //      let mut  find_sentences:Vec<&str>=Vec::new();

     //      for sen in split_sentence {
              
     //          //Si le mot est trouver dans une phrase alors je le met dans le vecteur
     //          if   sen.contains(word)  {
     //                find_sentences.push(sen);
     //          }

     //      }

     //      let k=*key;

     //      let _=result.insert(k, find_sentences);

     // }


     // for (file_name,sentences) in result.iter() {

     //     if sentences.len() >0  {

     //           println!("");

     //           println!("Dans {file_name} on n'a ");

     //           println!("");

     //           for sentence in  sentences {

     //            println!("{sentence}");

     //           }

     //     }
         
     // }



     // dbg!(file_contents.map);


     // Si case_sensitive==false on doit toujour prendre tous les fichier

     // dbg!(last_arg,search_word,files,case_insensitive);

}

/*fn main() {
    println!("Hello, world!");
    let mut x:i32 = 15;
    println!("El valor de x es:{}",x);
     if x % 2==0
                                   {println!("Primer valor de x es:Par");}
                                   else {println!("El Primer valor de x es : Impar");
                                }
                               x = 20 ;
                               println!("El segundo valor de x es:{}",x);
                               if x % 2 == 0 
                               {println!("El Segundo valor de x es: Par ");
                            }
                            else {println!("El Segundo valor de x es:Impar ");
                        }
                                  }*/
               
               
               
               
                /*  fn espar (p : i32) -> bool{
                                if p % 2 == 0 {
                                    println!("El número {} es par",p);
                                    true
                                }
                                else {
                                    println!("El número {} es Impar",p);
                                    false 
                                }
                            }
                            fn main () 
                            { let x:i32 = 15;
                                let p:i32 = 15;
                                println!("El número {} es par?{}",x,espar(p));

                            }  */            
                              
                              
                              /*fn main () 
                             { println!("{0} tiene {1} años y trabaja en {2} desde hace {1} años y estudia Rust", "Carlos",25,"Bolivia");
                             } */

               /*  fn main () 
                { 
                    let x:&str = "Miercoles";
                    match x.to_uppercase().as_str()
                    { "LUNES"| "MARTES"|"MIERCOLES"|"JUEVES"|"VIERNES" => println!("El dia es lastimosamente Laboral, XD"),
                        "SABADO"| "DOMINGO"=> println!("El dia es de descando Jóven"),
                       _ => println!("Se desconoze el dia")
                
                }

                    } */

                        //
                  /*  fn fibonacci (n:u32)-> u32 
                   {
                    if n <= 1 
                    { return n;
                    }
                    let mut a = 0;
                    let mut b = 1;

                    for _ in 1..=n 
                    { let c = a+b;
                        a = b;
                        b = c;
                        
                       


                    }
                     a }
                    fn main() 
                    {
                        let j:u32 = 6;
                        println!("El N_esimo termino del numero  {0} es: {1}",j, fibonacci(j-1));
                    }*/
    

   /*  fn fibonacci (n:u32)-> u32 
                   {
                    if n <= 1 
                    { return n;
                    }
                    let mut a = 0;
                    let mut b = 1;
                    let mut i= 2;

                        while i <= n
                    { let c = a+b;
                        a = b;
                        b = c;
                        i = i+1;
                        
                       


                    }
                     a }
                    fn main() 
                    {
                        let j:u32 = 8;
                        println!("El N_esimo termino del numero  {0} es: {1}",j, fibonacci(j));
                    }*/
              
                       
                   
                
             /* fn main () 
              {
                let x :&str = "diciembre";
                match x.to_uppercase().as_str()
                { "ENERO" | "MARZO" | "MAYO" |"JULIO" | "AGOSTO" |"OCTUBRE" |"DICIEMBRE" =>  println!("El mes tiene 31 días"),
                "FEBRERO" =>println!("EL MES TIENE 28/29 DIAS CON EL VICIESTO"), 
                "ABRIL"|"JUNIO"|"SEPTIEMBRE"|"NOVIEMBRE" => print!("EL MES TIENE 30 DÍAS"),
                _ => println!("SE DESCONOCE EL VALOR AGREGADO ",)

            }
              }
 */

 struct  Numero  {
    valor:u64
 }
 impl Numero 
 { fn new(valor:u64) -> Self  {
    Numero{valor}
}
 fn es_par(&self) -> bool {self.valor % 2 == 0}
 fn es_primo(&self) -> bool 
 {   if self.valor <= 1 {return false;}
      
          if self.valor == 2 {return true;}
              if self.valor % 2 ==0 {return false;}
               let redondeado = (self.valor as f64).sqrt() as u64;
               let mut i = 3;
               while i <= redondeado 
               { 
                if self.valor % i == 0 {return false;}
                   i= i+2;    
               }
                   true

 }
                  fn es_raizdigital(&self)-> u64 {  if self.valor < 10 {return self.valor;}
                            let mut x = 0;
                            let mut p = self.valor;
                        while p > 0           { x += p % 10;
                                                     p /= 10 ;}
                                                    if x < 10 {return x;}
                                                    else  { let  nuevo = Self{valor:x};
                                                              return nuevo.es_raizdigital ()} 
                                                        
                                                        }
            fn posicion_a(&mut self)-> u64 
                                 {let mut cadena = self.valor.to_string();
                                    let variable1 = 2;
                                    let variable2 = "2";
                                    let longitud = cadena.len();
                                    let izquierda = &cadena [..(variable1-1)];
                                    let parte = &cadena [(variable1-1)..longitud];
                                    cadena = format!("{}{}{}",izquierda,variable2,parte);
                                   self.valor = cadena.parse::<u64>().unwrap();
                                   return self.valor;


                                }                                            
                         
                        
                             }
  
 fn main () {
let n1 = Numero :: new(1545);
println!("El número {} es par?:{}",n1.valor,n1.es_par());
let x = Numero :: new(1);
println!("El número {} es un primo?:{}",x.valor,x.es_primo());
let n2 = Numero :: new (0);
  println!("La raiz digital del numero {} es: {}", n2.valor, n2.es_raizdigital());
  let mut  n = Numero :: new (134789);
  let nuevo = n.posicion_a();
  println!("La nueva posicion del numero {} es: {}",n.valor,nuevo);


}
                
//#![windows_subsystem = "windows"]
use macroquad::{miniquad::Backend, prelude::*};

use rayon::prelude::*;

use std::time::{Instant};

struct Clock {
    last: Instant,
    sum : f32,
    current:(usize,usize),
}
impl Clock {
    fn new() -> Self{
            Self{
                last:Instant::now(),
                sum : 0.,
                current:(0,1),
            }
    }

    fn t (&self)  -> f32{
        match self.sum % 1. {
            n if n < 0.25 => {0.},
            n if n >= 0.75 => {1.},
            n => { 
                let t= (n - 0.25) * 2.; 
                t * t
            },
        }
    }
    fn advance(&mut self) {
        let now = Instant::now();
        self.sum += (now  - self.last).as_secs_f32();
        self.last =now ;


        if self.sum.floor()%10. != self.current.1 as f32 {
                self.current.0 = self.current.1;
                self.current.1 = (self.current.1 + 1)%10;
        }

        //match   self.sum.floor()  % 10.- self.current.0 as f32  {
        //    n if n < 0.  => {
        //        self.current.0 = self.current.1;
        //        self.current.1 = 0;
        //    },
        //    n if n > 0. => {
        //        self.current.0 = self.current.1;
        //        self.current.1 = (self.current.1+1)%10;
        //    },
        //    _ =>{/* DO NOTHING*/},
        //}

    }
}

enum NumberKind{
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}


impl NumberKind {
    fn tethers(&self) ->[((f32,f32),(f32,f32),f32);4] {
        use NumberKind::*;
        match self{
                Zero => {
                    [((1.,0.5),(0.5,0.), 0.01),
                     ((0.5,0.),(0.,0.5),0.01),
                     ((0.,0.5),(0.5,1.), -0.01),
                     ((0.5,1.),(1.,0.5), -0.01),
                    ]
                },
                One => {
                    [((0.,0.3),(0.5,0.), 0.00001),
                     ((0.5,0.0),(0.4888,1.0),0.01),
                     ((0.2,1.0),(0.5,1.), 0.0001),
                     ((0.5,1.),(0.8,1.0), 0.0001),
                    ]
                },
                Two => {
                    [((0.,0.3),(1.0,0.1), 0.002),
                     ((1.0,0.1),(0.5,0.5),0.001),
                     ((0.5,0.5),(0.0,1.), 0.001),
                     ((0.0,1.),(1.0,1.0), 0.002),
                    ]

                } ,
                Three =>{
                    [((0.,0.4),(1.0,0.2), 0.005),
                     ((0.5,0.5),(1.0,0.8), -0.002),
                     ((1.0,0.2),(0.5,0.5),0.002),
                     ((1.0,0.8),(0.0,1.0), -0.002),
                    ]
                } ,
                Four =>{
                    [((0.,0.5),(0.5,0.0), 0.001),
                     ((0.5,0.0),(0.48888,0.5),0.001),
                     ((0.,0.5),(1.0,0.5),0.001),
                     ((0.488888,0.5),(0.5,1.0),0.001),
                    ]
                } ,
                Five => {
                    [((0.,0.0),(0.1,0.5), 0.001),
                     ((0.0,0.0),(1.,0.0),0.001),
                     ((0.,1.0),(1.0,0.75),-0.003),
                     ((0.1,0.5),(1.,0.75),0.001),
                    ]

                },
                Six => {
                    [((0.,0.5),(1.0,0.0), 0.001),
                     ((0.0,0.5),(1.,0.7), 0.001),
                     ((0.,0.5),(0.3,1.0),- 0.003),
                     ((0.3,1.0),(1.,0.7),-0.003),
                    ]
                },
                Seven =>{
                    [((0.,0.0),(1.0,0.0), 0.001),
                     ((1.0,0.0),(0.0,1.0), 0.001),
                     ((0.,0.5),(0.5,0.5),- 0.00001),
                     ((0.5,0.5),(0.8,0.5),-0.00001),
                    ]
                } ,
                Eight => {
                    [((0.,0.2),(1.0,0.2), 0.003),
                     ((1.0,0.2),(0.0,0.8), 0.00001),
                     ((0.,0.8),(1.0,0.8), -0.003),
                     ((0.0,0.2),(1.0,0.8),0.001),
                    ]
                },
                Nine =>{ 
                    [((0.2,0.4),(0.9,0.0), 0.004),
                     ((0.9,0.0),(1.0,0.4), 0.004),
                     ((1.,0.4),(0.2,0.4), -0.003),
                     ((1.0,0.4),(0.5,1.0),-0.003),
                    ]
                } ,
        }

    }

}

struct Number {
    anker:(f32,f32),
    width:f32,
    height:f32,
    kind:NumberKind,
}


impl Number {
    fn functions(&self) -> [Parabel;4] {
        self.kind.tethers().map( |item | 
            Parabel::new((item.0.0 * self.width +  self.anker.0,
                    item.0.1* self.height + self.anker.1),
                    (item.1.0 * self.width +  self.anker.0,
                    item.1.1* self.height + self.anker.1)
                    ,item.2)
        )
    }

    fn new(a:(f32,f32),w:f32,h:f32,kind:usize)->Self{
        use NumberKind::*;
        Self{
            anker:a,
            width:w,
            height:h,
            kind:match kind {
                0 =>Zero,
                1 =>One,
                2 =>Two,
                3 =>Three,
                4 =>Four,
                5 =>Five,
                6 =>Six,
                7 =>Seven,
                8 =>Eight,
                9 =>Nine,
                number => {panic!("unknown type of digit number : {number}")}
            }
        }

    }
}


struct Parabel {
    func: Box<dyn Fn(f32) -> f32 + Send + Sync>,
    start: (f32,f32),
    end: (f32,f32),
    a : f32,
}

impl Parabel{
     fn new ( a : (f32, f32) , b : (f32 , f32),a_param:f32) -> Self {
            let _b = ((b.1 - a.1) - a_param * (b.0.powi(2) - a.0.powi(2))) / (b.0 - a.0);
            let _c = a.1 - a_param * a.0.powi(2) - _b* a.0;
            let func = Box::new(move |x: f32 | a_param * x.powi(2) + _b * x + _c);
        Self {
            func :  func,
            start : a,
            end : b,
            a : a_param,
        }
    }
    fn apply(&self, x :f32) -> f32 { (self.func)(x) } 
    #[allow(unused)]
    fn get_c(&self) -> f32{
        self.start.1 - self.a * self.start.0.powi(2) - self.get_b()* self.start.0
    }
    fn get_b(&self) -> f32{
            ((self.end.1 - self.start.1) - self.a * (self.end.0.powi(2) - self.start.0.powi(2))) / (self.end.0 - self.start.0)
    }
    fn len(&self) -> f32 { arclen_bound(self.start.0,self.end.0,self.a,self.get_b()) }
}

fn arclen_bound(a:f32,b:f32, param_a : f32, param_b:f32) -> f32{
    let gross_f = move |x: f32| {
        let u = 2. * param_a * x + param_b;
        let s = (1. + u * u).sqrt();
        1. / (4. * param_a) * (u * s + (u + s).ln())
    };
    (gross_f)(b) - (gross_f)(a)
}

fn arclen_x(x:f32,param_b: f32, param_a : f32,target: f32, n: u32) -> f32 {
    let klein_f = move |x: f32| ((2. * param_a * x + param_b).powi(2) + 1.).sqrt();
    let gross_f = move |x: f32| {
        let u = 2. * param_a * x + param_b;
        let s = (1. + u * u).sqrt();
        1./(4.*param_a)*(u*s+(u+s).ln())
    };
    let f0 = gross_f(x); 
    let mut xn: f32 = target; 
    for _ in 0..n {
        let g = gross_f(xn) - f0 - target;
        xn = xn - g /  klein_f(xn);
    }
    xn
}

fn draw_vec(vec :&[(f32,f32)]) {
    if vec.len() == 0 {return ;}
    let mut p : (f32,f32) = vec[0];
    for i in  1..vec.len() {
        let q = vec[i];
        draw_line(p.0, p.1 , q.0 , q.1,2.,Color::from_hex(0x8888CC));
        p = q;
    }

}


#[allow(unused)]
fn draw_func(f: &Parabel, a : f32,  b:f32,nsample: usize ) { 
    let mut p : (f32,f32) = (a, f.apply(a));
    for i in fiter(a,b,nsample){
        let q = (i,f.apply(i));
        draw_line(p.0, p.1 , q.0 , q.1,2.,Color::from_hex(0xFFFFFF));
        p = q;
    }
}

#[allow(unused)]
fn newton (param_a:f32 , param_b:f32 , d:f32, xn : f32, target : f32, depth: usize)-> f32 {
    let f = |x: f32| -> f32 {
        let t = 2.0 * param_a * x + param_b;
        (1.0 / (4.0 * param_a))
            * ( t * (1.0 + t.powi(2)).sqrt()
                + (t + (1.0 + t.powi(2)).sqrt()).abs().ln() )
    };
    let fp = |x:f32 | -> f32 { 
        ((2.*param_a*x + param_b).powi(2) + 1.).sqrt()
    };
    let mut xn = xn;

    for _ in 0..depth{
        let xn1 = xn - (f(xn) - f(d) - target)/ fp(xn);
        xn = xn1;
    }
    xn

}


fn fiter(a: f32, b : f32 , n : usize) -> Vec<f32>  {
    //assert!(a <= b);
    let mut v : Vec<f32> = Vec::new();
    let step = (b-a )/ n as f32;
    for i in 0..n{
        v.push(a + i  as f32 * step);
    }
    v
}
fn middle_fns(n1:&Number,n2:&Number,t:f32,nsample:usize) -> [Vec<(f32,f32)>;4] {
    n1.functions().iter().zip(n2.functions()).map(|(f1,f2)| middle_fn(&f1,&f2,t,nsample)).collect::<Vec<_>>().try_into().unwrap()
}
fn middle_fn(f1: &Parabel,f2: &Parabel,t:f32,nsample: usize )-> Vec<(f32,f32)>{
    let f1_len = f1.len();
    let f2_len = f2.len();
    
    let out =  vec![(0.0_f32 , 0.0_f32);nsample];
    let f1_stepsize = f1_len / nsample as f32 ;
    let f2_stepsize = f2_len / nsample as f32 ;

        out.into_par_iter().enumerate().map(|(i,_)| {
        let x1 = arclen_x(f1.start.0,f1.get_b(),f1.a,f1_stepsize * i as f32,10);
        let x2 = arclen_x(f2.start.0,f2.get_b(),f2.a,f2_stepsize * i as f32,20);

        let f1_point = (x1,f1.apply(x1));
        let f2_point = (x2,f2.apply(x2));

        let mvector = (f2_point.0 - f1_point.0,f2_point.1 - f1_point.1 );
        let m_point = (f1_point.0 + mvector.0 * t  , f1_point.1 + mvector.1 * t) ;
        m_point
        }).collect()
}



#[macroquad::main("basic")]
async fn main() {
    //const fn move_x(x:f32)-> f32{ (x + 0.05 )%1. }

    let _f1 = Parabel::new((100.,400.),(200.,900.),0.01);
    let _f2 = Parabel::new((100.,400.),(200.,900.),0.20);


    let numbers = [Number::new((200.,200.),200.,400.,0)
    ,Number::new((200.,200.),200.,400.,1)
    ,Number::new((200.,200.),200.,400.,2)
    ,Number::new((200.,200.),200.,400.,3)
    ,Number::new((200.,200.),200.,400.,4)
    ,Number::new((200.,200.),200.,400.,5)
    ,Number::new((200.,200.),200.,400.,6)
    ,Number::new((200.,200.),200.,400.,7)
    ,Number::new((200.,200.),200.,400.,8)
    ,Number::new((200.,200.),200.,400.,9)];

    let mut clock = Clock::new();

    loop {
        clock.advance();
        
        for vec in middle_fns(&numbers[clock.current.0],&numbers[clock.current.1],clock.t(),500){
        //for vec in middle_fns(&numbers[clock.current.0],&numbers[clock.current.0],clock.t(),500){
            draw_vec(&vec);
        }



        next_frame().await;

    }
}

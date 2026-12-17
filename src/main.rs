use std::{env, fs, process};
use std::collections::HashMap;
use std::iter::Peekable;
use std::error::Error as E;

#[derive(Debug)]
enum Error {
    ParseError {line: usize, message: String},

}

struct Header {
    supervisor: Option<u64>,
    users: HashMap<String, u64>
}


enum Event {
    Pin {name: String, number: u64},
    Cancel,
    Tamper,
    Tick,
    DoorOpen,
    DoorClosed,
    BoltExtended,
    BoltRetracted,
    Reset (u64)
}



impl Header {

    fn new () -> Self {
        Self{supervisor: None, users: HashMap::new()}
    }

    fn add_user (&mut self, name:&str, pin_string:&str) -> Result<(), Box<dyn E>> {

        if self.users.contains_key(name){
            Err("".into())
        } 
        else{
            if !verify_username(name){
                return Err("".into());
            }
            let pin = parse_pin(pin_string)?;
            self.users.insert(String::from(name), pin);
            Ok (())
        
        }
    }

    fn add_supervisor (&mut self, pin_string:&str) -> Result<(), Box<dyn E>>{
        
        if self.supervisor.is_some() {
        
            Err("".into())
        }
       else {
        let pin =  parse_pin(pin_string)?;
        self.supervisor = Some(pin);
        Ok(())
        }
}

}


fn parse_pin (pin_string: &str) -> Result<u64,Box<dyn E>>{

        if pin_string.len() >= 4 && pin_string.len() <= 8 {
        let pin = pin_string.parse::<u64>()?;
        Ok(pin)
        }
    else
    {
    Err("".into())
    }
}

fn verify_username(username: &str) -> bool{
    !username.is_empty() && username.chars().all(|c| c.is_ascii_lowercase())
}



fn parse_header<'a, I> (lines: &mut Peekable<I>) -> Result <Header, Error> where
I : Iterator<Item = (usize, &'a str)>
{
    let mut header = Header::new();
    while let Some(&(line_number, line)) = lines.peek(){
       
        if line.is_empty(){
            lines.next();
            continue;
        }

        let mut parts = line.split_whitespace();
        let command = parts.next();


        match command {
            Some("#") => {
                lines.next();
                continue;
            }

            Some("USER") => {
                if let Some(name) = parts.next() && let Some(pin_string) = parts.next()  && !parts.next().is_some() {
                    header.add_user(name, pin_string).map_err(|_| Error::ParseError{line: line_number, message: "tried creating a USER with malformed input".into()})?;
                }
                else{
                    return Err(Error::ParseError{line: line_number, message: String::from("tried creating a USER with malformed input")});
                }

            }

            Some("SUPERVISOR") => {
                if let Some(pin_string) =  parts.next() && !parts.next().is_some() {
                    header.add_supervisor(pin_string).map_err(|_| Error::ParseError{line: line_number, message: "tried creating a SUPERVISOR with malformed input".into()})?;
                }
                else {
                return Err(Error::ParseError{line: line_number, message: String::from("tried creating a USER with malformed input")});
                }
            }
            _ => {break; }
            }
        lines.next();
    }
    
    Ok(header)
}

fn parse_body<'a, I> (lines: I, header: &Header) -> Result <Vec<(u64,Event)>, Error> where
I: Iterator<Item = (usize, &'a str)>
{

    let mut events:Vec<(u64, Event)> = Vec::new();
    let mut ms_passed = 0;

    for line in lines{
        
        let (line_number, string) = line;
 

        if string.is_empty(){
            continue;
        }

        let mut parts = string.split_whitespace();
        let first_part = parts.next();
        
        if let Some("#") = first_part{
            continue;
        }


        let time = first_part.ok_or(Error::ParseError { line: line_number, message: "first argument of any event should be time".into()})?
            .parse::<u64>().map_err(|_| Error::ParseError { line: line_number, message: "time must be specified as a number".into()})?;
        
        if time < ms_passed{
            return Err(Error::ParseError { line: line_number, message: "time cannot be smaller than a previous event".into()});
        }
        ms_passed = time;

        match parts.next() {
            Some("PIN") => {
                if let Some(name) = parts.next() && let Some(pin_string) = parts.next() && !parts.next().is_some() && verify_username(name){
                    let pin = parse_pin(pin_string).map_err(|_| Error::ParseError { line: line_number, message: "pin is incorrect".into() })?;
                    //header.find_user();
                    events.push((time, Event::Pin{name: String::from(name), number: pin} ));
                }
                else{
                    return Err(Error::ParseError { line: line_number, message: "tried creating a PIN with malformed input".into() });
                }
            }
            Some("CANCEL") => {
                if !parts.next().is_some(){
                    events.push((time, Event::Cancel));
                }
                else{
                    return Err(Error::ParseError { line: line_number, message: "tried creating a CANCEL with malformed input".into() });
                }

            }
            Some("TAMPER") => {
                if !parts.next().is_some(){
                    events.push((time, Event::Tamper));
                }
                else{
                    return Err(Error::ParseError { line: line_number, message: "tried creating a CANCEL with malformed input".into() });
                }
            }
            Some("TICK")   => {
                if !parts.next().is_some(){
                    events.push((time, Event::Tick));
                }
                else{ 
                    return Err(Error::ParseError { line: line_number, message: "tried creating a CANCEL with malformed input".into() });
                }
            }
            Some("DOOR")   => {
                let second_arg = parts.next();
                match second_arg {
                    Some("OPEN") => {

                        if !parts.next().is_some(){
                            events.push((time, Event::DoorOpen));
                        }
                        else{
                            return Err(Error::ParseError { line: line_number, message: "tried creating a DOOR with malformed input".into() });
                            }
 
                    }
                    Some("CLOSED") => {
                        if !parts.next().is_some(){
                            events.push((time, Event::DoorClosed));
                        }
                        else{
                            return Err(Error::ParseError { line: line_number, message: "tried creating a DOOR with malformed input".into() });
                            }
                    }
                    _ => {
                            return Err(Error::ParseError { line: line_number, message: "tried creating a DOOR with malformed input".into() });
                    }

                }
            }
            Some("BOLT")  => {

                let second_arg = parts.next();
                match second_arg {
                    Some("EXTENDED") => {

                        if !parts.next().is_some(){
                            events.push((time, Event::BoltExtended));
                        }
                        else{
                            return Err(Error::ParseError { line: line_number, message: "tried creating a DOOR with malformed input".into() });
                            }

                    }
                    Some("RETRACTED") => {
                        if !parts.next().is_some(){
                            events.push((time, Event::BoltRetracted));
                        }
                        else{
                            return Err(Error::ParseError { line: line_number, message: "tried creating a DOOR with malformed input".into() });
                            }
                    }
                    _ => {
                        return Err(Error::ParseError { line: line_number, message: "tried creating a DOOR with malformed input".into() });
                    }

                }
            }


            Some("RESET") => {
                if  let Some(pin_string) = parts.next() && !parts.next().is_some(){
                    let pin = parse_pin(pin_string).map_err(|_| Error::ParseError { line: line_number, message: "tried parsing a PIN with bad input".into()})?;
                    events.push((time,Event::Reset(pin)));
                }
                else{

                        return Err(Error::ParseError { line: line_number, message: "tried creating a RESET with malformed input".into() });

                }

            }
            _ => {

                        return Err(Error::ParseError { line: line_number, message: "command is unknown".into() });
            } 
        }

    }
    Ok(events)

}


fn run(script: &str) -> Result<(), Error> {


    let mut lines = script.lines().enumerate().map(|(i,l)| (i + 1, l.trim())).peekable();
     let header = parse_header(&mut lines)?;
     parse_body(&mut lines, &header)?;

        println!("0 CMD EXTEND_BOLT");
        println!("0 STATE LOCKED");
    Ok(())
}


fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(path) = args.last() else {
        eprintln!("usage: dual-control-lock [--audit <file>] <script>");
        process::exit(2);
    };
    let script = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error: cannot read {path}: {e}");
            process::exit(2);
        }
    };
    
    match run(&script) {
        Err(Error::ParseError { line, message }) => {
            eprintln!("error: line {line}: {message}");
            process::exit(2);
        }
        Ok(_) => {}
    }
}

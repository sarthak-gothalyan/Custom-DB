#![allow(non_snake_case)]

use std::fs::File;
use std::io::{Read, SeekFrom, Seek};

fn main() {
    // Env/Seting variables
    const BUFFER_SIZE: usize = 256;

    let mut file: File = File::open("./data-files/test.csv").expect("File does not exist");

    let mut bytes: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
    let mut bytesRead = file.read(&mut bytes).expect("File read failed");
    if bytesRead == 0 {
        println!("Empty file test.csv");
        return;
    }

    let mut contents: String;
    let mut prevContents: String = String::new();
    let mut dataTypes: Vec<String> = Vec::new();
    let mut unreadBytes: i64 = 0;

    // Read data types
    loop {
        contents = String::from_utf8((&bytes[0..bytesRead])
                    .to_vec())
                    .expect("Corrupted data");
        match contents.find('\n') {
            None => 'processContents: {
                println!("{contents} none");

                let mut startIndex = 0;
                // join first element and previous leftover and push it
                match contents.find(',') {
                    None => {
                        // large column name
                        prevContents.push_str(&contents);
                        break 'processContents;
                    }
                    Some(i) => {
                        if prevContents.is_empty() {
                            if i == 0 { startIndex = i+1; }
                        } else {
                            if i == 0 {
                                dataTypes.push(prevContents);
                            }
                            else {
                                prevContents.push_str(&contents[..i]);
                                dataTypes.push(prevContents);
                            }
                            prevContents = String::new();
                            startIndex = i+1;
                        }
                        // the string is only ','
                        if startIndex >= contents.len() { break 'processContents; }
                    }
                }


                let mut tempDataTypes: Vec<String> = contents[startIndex..]
                                                        .split(',')
                                                        .map(String::from)
                                                        .collect();

                if tempDataTypes.len() == 0 {
                    println!("Corrupted csv, read was corrupted");
                    return;
                }
                // dont read the last element if end is not comma
                if contents.chars().last().unwrap() != ',' {
                    prevContents = tempDataTypes.last().unwrap().to_string();
                    tempDataTypes.pop();
                }
                dataTypes.append(&mut tempDataTypes);

                println!("{:?}", dataTypes);
            }
            Some(i) => {
                println!("{contents} Some");
                
                if i == 0 {
                    if !prevContents.is_empty() {
                        dataTypes.push(prevContents);
                        prevContents = String::new();
                    }
                    unreadBytes = (bytesRead - i) as i64;
                    break;
                }

                let mut startIndex = 0;
                match contents.find(',') {
                    None => {
                        // part of data type of last column
                        prevContents.push_str(&contents[0..i]);
                        dataTypes.push(prevContents);
                        break;
                    }
                    Some(i) => {
                        if prevContents.is_empty() {
                            if i == 0 { startIndex = i+1; }
                        } else {
                            if i == 0 {
                                dataTypes.push(prevContents);
                            }
                            else {
                                prevContents.push_str(&contents[..i]);
                                dataTypes.push(prevContents);
                            }
                            prevContents = String::new();
                            startIndex = i+1;
                        }
                        // the string is only ','
                        if startIndex >= contents.len() { break; }
                    }
                }

                let mut tempDataTypes: Vec<String> = contents[startIndex..i]
                                                        .split(',')
                                                        .map(String::from)
                                                        .collect();

                if tempDataTypes.len() == 0 {
                    println!("Corrupted csv, read was corrupted");
                    return;
                }
                dataTypes.append(&mut tempDataTypes);

                println!("{:?}", dataTypes);

                // contents are read now stop reading
                unreadBytes = (bytesRead - i) as i64;
                break;
            }
        }
        bytesRead = file.read(&mut bytes).expect("File read failed");
        if bytesRead == 0 {
            println!("file does not have any data");
            return;
        }
    }

    let i: usize = (contents.len() - unreadBytes as usize) + 1 as usize;
    println!("{:?}", &contents[i..]);
}

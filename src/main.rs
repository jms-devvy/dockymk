use rand::Rng;
use rand::RngExt;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::Write;
use std::io::stdin;
use std::process::{Command, Stdio, exit};

static DEFAULTREMOTETHROWAWAYPATH: &str = "~";

fn main() {
    println!(
        r#"



                                                                         -----. .
                                                                        .=++++::@+.
                                                                        .=+**+:=@#*:
                                                               .=++=+++++++++=::.....    :++:
                                                               .=++=++++++=++=::         =*#*-.
                                                          .======+++======++++=====.     -*##+====-:
               .....                                      .===++++++++==++++++=+===.     .=*******=.
              .-=+::*+.                               .--========+++======+++===========+***=---:.
             ..-=*--+::::. .                       .. .=**###########**#######*#########***+.   ..
             ::--.::-:-:::-:-:---+#**=.         ..::..:-=++++++++++++++++++++++++++++++====::::::::.
            .:=.....:::::-++**==:-+@@%+%#.             :=++++++++++**++++++++++++++++++++-.
               ....-:-::-==+*+*==++%%%#%@#.            :==+++++++++*#*+++++++++++++++++=.
                  ....:.:--=***=:--+****@@- ..:.  .::::---=***#%@@#+++++++++++++++++=-.
                   .:::...:::::::-=***=:#@%.      :==+=+==+==#@@@@@%++++++++++++==-.     .*:
                    .::..........:::==-:-%@=..:...:+++=+==+=---==+#%%%*+++==--+*****++++++%#+:
                     .:.....      .==-:::.:::::..::----======:::-===-::::::::::::::::-=*+-%%+=.
                      .: ..         .:::+:-==--:-::++++++===-:-========-:-========-::.:+=:+=+=.
                      .:..-.          .:+*:=+:  ..:::::::::::::::::::::::--------------=-:.:..
                      .@: ::          -@-#.-:.    .:::::............:::.....:::::. ....-:.:.
                      .@= :*.         =%:=::-    .:+@%*::...................:=+=---.....::=
                     .+#: .=.         -+:++      .:@@@%-:. ..--:           :*@@@%=:-.:-*=--
                                                  .:+%-::.                 .-@@@@-:: .::::
                                                                             :::::.





"#
    );
    println!("[*] WELCOME TO DOCKYMK [*]");
    let args: Vec<String> = env::args().collect();
    let valid_args: Vec<String> = vec!["h".to_string(), "au".to_string(), "dshell".to_string()];
    let mut valid_arg_found = false;
    if args.len() < 2 {
        println!("[!] Bad arguments. Use './dockymk h' (or 'cargo run h') for help[!]");
    }
    for valid_arg in valid_args {
        if valid_arg == args[1] {
            valid_arg_found = true;
        }
    }
    if !valid_arg_found {
        println!("[!] Bad arguments. Use './dockymk h' (or 'cargo run h') for help[!]");
    }

    if args[1] == "au" {}
    if args[1] == "dshell" {
        let existing_or_new = input("[?] Existing or new project? (e/n)".to_string());
        if existing_or_new == "e" {
            let mut selected_projop: Option<HashMap<String, String>> = None;
            //keeps getting input from the user until a project is found
            while selected_projop == None {
                selected_projop = project_select_shell();
            }
            let selected_proj = selected_projop.unwrap();

            if input("[?] Connect? (y/n): ".to_string()) == "y" {
                let mut connect_type: String = "".to_string();
                while connect_type == "" || connect_type == "h" {
                    connect_type = input("[?] Connect type? (h for help)".to_string());
                    match connect_type.as_str() {
                        "h" => println!(
                            "check -> show running docker instances.\nkill -> kill a docker instance\nportapp -> port an file to a docker instance"
                        ),
                        "check" => connect(
                            &selected_proj["ip"],
                            &selected_proj["password"],
                            &["docker ps".to_string(), "exit".to_string()],
                        ),

                        "kill" => connect(
                            &selected_proj["ip"],
                            &selected_proj["password"],
                            &[
                                format!("docker stop {}", &selected_proj["containername"])
                                    .to_string(),
                                "exit".to_string(),
                            ],
                        ),
                        "portapp" => {
                            let local_path = input("[?] Local file path?: ".to_string());
                            let filename = get_filename_of_path(&local_path);
                            println!("{}", filename);
                            let remote_path =
                                input("[?] File path within docker instance?: ".to_string());
                            let mut start_after = String::new();
                            while start_after != "y" && start_after != "n" {
                                start_after = input(
                                    "[?] Start as background process once ported? (y/n): "
                                        .to_string(),
                                );
                                if start_after != "y" && start_after != "n" {
                                    println!("[!] Please enter y/n");
                                }
                            }
                            println!("[-] You will be prompted for a password [-]");
                            transfer_scp(&local_path, &remote_path, &selected_proj["ip"]);
                            if start_after == "n" {
                                connect(
                                    &selected_proj["ip"],
                                    &selected_proj["password"],
                                    &[
                                        format!(
                                            "docker cp {} {}:{}",
                                            format!("{}/{}", DEFAULTREMOTETHROWAWAYPATH, filename),
                                            &selected_proj["containername"],
                                            &remote_path
                                        ),
                                        format!("rm {}/{}", DEFAULTREMOTETHROWAWAYPATH, filename),
                                        "exit".to_string(),
                                    ],
                                );
                            }
                            if start_after == "y" {
                                connect(
                                    &selected_proj["ip"],
                                    &selected_proj["password"],
                                    &[
                                        format!(
                                            "docker cp {} {}:{}",
                                            format!("{}/{}", DEFAULTREMOTETHROWAWAYPATH, filename),
                                            &selected_proj["containername"],
                                            &remote_path
                                        ),
                                        format!("rm {}/{}", DEFAULTREMOTETHROWAWAYPATH, filename),
                                        format!("./{}/{}", &remote_path, filename),
                                        "exit".to_string(),
                                    ],
                                );
                            }
                        }
                        &_ => println!("[!] Invalid input. Input h for help. [!]"),
                    }
                }
            }
        }

        if existing_or_new == "n" {
            let name = input("[?] Project name: ".to_string());
            let ip = input("[?] Machine user@ip: ".to_string());
            let password = input("[?] Machine password: ".to_string());
            let mut yninitdocker: String = String::new();
            while &yninitdocker != "y" && &yninitdocker != "n" {
                yninitdocker = input("[?] Initialise new docker container? (y/n)".to_string());
                if yninitdocker != "y" && yninitdocker != "n" {
                    println!("[!] Please enter either y or n [!]");
                }
            }
            let mut containername: String = "".to_string();
            if yninitdocker == "n" {
                containername = input("[?] Existing Docker container name: ".to_string());
            }
            if yninitdocker == "y" {
                println!("[*] Entering docker init [*]");
                containername = input("[?] Desired docker container name: ".to_string());
                let container_to_pull = input("[?] Docker image to pull: ".to_string());
                //connects, pulls, and then initalises and runs a new docker
                connect(
                    &ip,
                    &password,
                    &[
                        format!("docker pull {}", container_to_pull),
                        format!(
                            "docker run -t -d --name {} {}",
                            containername, container_to_pull
                        ),
                        "exit".to_string(),
                    ],
                );
            }

            add_proj_to_json(
                "project_servers_info.json".to_string(),
                ip,
                password,
                name,
                containername,
            );
            println!("Contents written!");
        }
    }
}

fn get_filename_of_path(path: &String) -> String {
    let split: Vec<&str> = path.split('/').collect();
    split[split.len() - 1].to_string()
}

fn transfer_scp(local_file_path: &String, remote_path: &String, ip: &String) {
    let mut child = match Command::new("scp")
        .arg(local_file_path)
        .arg(format!("{}:{}", ip, DEFAULTREMOTETHROWAWAYPATH))
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[!] Failed to start scp {e}");
            return;
        }
    };

    match child.wait() {
        Ok(status) if status.success() => {
            println!("[+] Transferred file to destination");
        }
        Ok(status) => {
            eprintln!("[!] scp exited: {status}");
        }
        Err(e) => {
            eprintln!("[!] Failed while waiting for scp: {e}");
        }
    }
}

fn add_proj_to_json(
    json_path: String,
    ip: String,
    password: String,
    name: String,
    containername: String,
) {
    let mut file_conts = get_existing_project_info(&json_path);

    //regenerates the file based on those in the mut file var
    // handrolling json absolutely awful from me tbh
    let mut char_array: Vec<char> = "{\"server_ip_and_pwords\": [".chars().collect();
    for proj in file_conts {
        let mut constructor: Vec<char> = format!(
            r#"{{"ip": {},
            "password": {},
            "name": {},
            "containername": {}
            }},"#,
            format!(r#""{}""#, proj["ip"]),
            format!(r#""{}""#, proj["password"]),
            format!(r#""{}""#, proj["name"]),
            format!(r#""{}""#, proj["containername"]),
        )
        .chars()
        .collect();

        char_array.extend(constructor);
    }
    //creates new project string without trailing comma
    let mut proj_to_add: HashMap<String, String> = HashMap::new();
    proj_to_add.insert("ip".to_string(), ip);
    proj_to_add.insert("password".to_string(), password);
    proj_to_add.insert("name".to_string(), name);
    proj_to_add.insert("containername".to_string(), containername);
    let mut newprojconstructor: Vec<char> = format!(
        r#"{{"ip": {},
        "password": {},
        "name": {},
        "containername": {}
        }}]}}"#,
        format!(r#""{}""#, proj_to_add["ip"]),
        format!(r#""{}""#, proj_to_add["password"]),
        format!(r#""{}""#, proj_to_add["name"]),
        format!(r#""{}""#, proj_to_add["containername"]),
    )
    .chars()
    .collect();

    char_array.extend(newprojconstructor);

    fs::write(json_path, char_array.iter().collect::<String>())
        .expect("[!] Error saving project info [!]");
}

fn sanitize(input: &String) -> bool {
    let mut verified: bool = true;
    let barred_chars: Vec<char> = vec!['\'', '"', '`', ';', ' '];
    let tovec: Vec<char> = input.chars().collect();
    for stringchar in &tovec {
        for barredchar in &barred_chars {
            if stringchar == barredchar {
                println!("[!] Banned char {} [!]", stringchar);
                verified = false;
            }
        }
    }
    if !verified {
        let unsanitisedmsgs: Vec<&str> = vec![
            "You know what you're doing.",
            "I hope your admin knows about this",
            "Don't think I won't snitch.",
            "If I could log things in neon red I would.",
            "You will be found.",
        ];
        let mut rng = rand::rng();
        println!(
            "\x1b[31m{}\x1b[0m",
            unsanitisedmsgs[rng.random_range(0..=unsanitisedmsgs.len() - 1)]
        );
    }

    return verified;
}

fn input(q: String) -> String {
    let mut buffer = String::new();
    let mut verified = false;
    while !verified {
        buffer.clear();
        println!("{}", q);
        std::io::stdin()
            .read_line(&mut buffer)
            .expect("Failed to read Input!");
        verified = sanitize(&buffer);
    }

    return buffer.trim().to_string();
}

fn get_existing_project_info(jsonfile: &String) -> Vec<HashMap<String, String>> {
    let info_unparsed = fs::read_to_string(jsonfile).expect("Failed to read json file. Please create a project_servers_info.json file in the directory.");
    let info = json::parse(&info_unparsed).expect("INVALID JSON FILE!");
    let mut projs_list: Vec<HashMap<String, String>> = Vec::new();

    //port json to vec<hashmap>

    for item in info["server_ip_and_pwords"].members() {
        let mut map: HashMap<String, String> = HashMap::new();
        map.insert(
            "ip".to_string(),
            item["ip"].as_str().unwrap_or("").to_string(),
        );
        map.insert(
            "name".to_string(),
            item["name"].as_str().unwrap_or("").to_string(),
        );
        map.insert(
            "password".to_string(),
            item["password"].as_str().unwrap_or("").to_string(),
        );
        map.insert(
            "containername".to_string(),
            item["containername"].as_str().unwrap_or("").to_string(),
        );
        projs_list.push(map);
    }
    return projs_list;
}

fn project_select_shell() -> Option<HashMap<String, String>> {
    let json_file: String = "project_servers_info.json".to_string();
    let projects_list = get_existing_project_info(&json_file);
    let project_name = input("[?] Project name: ".to_string());
    let mut selected_proj: HashMap<String, String> = HashMap::new();
    let mut found: bool = false;
    for project in projects_list {
        if project_name == project["name"] {
            selected_proj = project;
            found = true;
        }
    }
    if found {
        return Some(selected_proj);
    }
    println!("[!] Project name not found [!]");
    None
}

fn connect(user: &String, pwd: &String, commands: &[String]) {
    let mut child = match Command::new("sshpass")
        .arg("-p")
        .arg(pwd)
        .arg("ssh")
        .arg("-tt")
        .arg("-o")
        .arg("StrictHostKeyChecking=accept-new")
        .arg(user)
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[!] Failed to start ssh {e}");
            return;
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        let excommands = commands;
        for cmd in excommands {
            if let Err(e) = writeln!(stdin, "{cmd}") {
                eprintln!("[!] Failed to send '{cmd}': {e}");
                break;
            }
        }
        let _ = stdin.flush();
    } // closing `stdin` signals EOF to the remote shell
    match child.wait() {
        Ok(status) => println!("[*] SSH exited with: {status}"),
        Err(e) => eprintln!("[!] Failed waiting on ssh: {e}"),
    }
}

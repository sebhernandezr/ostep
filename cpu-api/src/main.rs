use nix::sys::wait::waitpid;
use nix::unistd::{close, execv, pipe, read, write};
use nix::{
    fcntl::{OFlag, open},
    sys::{stat::Mode, wait::wait},
    unistd::{ForkResult, fork, getpid, getppid},
};

fn main() {
    // main_libc();
    main_nix();
}

// fn main_libc() {
//     let mut x = 1;
//     let pid = unsafe { libc::getpid() };
//     println!("[main] pid: {}, x: {}", pid, x);
//     let rc = unsafe { libc::fork() };
//
//     if rc < 0 {
//         eprintln!("fork failed");
//     } else if rc == 0 {
//         let pid = unsafe { libc::getpid() };
//         let ppid = unsafe { libc::getppid() };
//         x = 3;
//         println!("[child] parent_pid: {}, child_pid: {}, x: {}", ppid, pid, x);
//     } else {
//         let pid = unsafe { libc::getpid() };
//         x = 2;
//         println!("[parent] parent_pid: {}, child_pid: {}, x: {}", pid, rc, x);
//         let _rc_wait = unsafe { libc::wait(null_mut()) };
//         // println!("rc_wait: {}", rc_wait);
//         // unsafe { libc::waitpid(rc, null_mut(), 0) };
//     }
// }

/*
Using a Pipe to Pass Data Between a Parent Process and a Child Process
The following example demonstrates the use of a pipe to transfer data between a parent process and a child process. Error handling is excluded, but otherwise this code demonstrates good practice when using pipes: after the fork() the two processes close the unused ends of the pipe before they commence transferring data.

#include <stdlib.h>
#include <unistd.h>
...


int fildes[2];
const int BSIZE = 100;
char buf[BSIZE];
ssize_t nbytes;
int status;


status = pipe(fildes);
if (status == -1 ) {
    /* an error occurred */
    ...
}


switch (fork()) {
case -1: /* Handle error */
    break;


case 0:  /* Child - reads from pipe */
    close(fildes[1]);                       /* Write end is unused */
    nbytes = read(fildes[0], buf, BSIZE);   /* Get data from pipe */
    /* At this point, a further read would see end-of-file ... */
    close(fildes[0]);                       /* Finished with pipe */
    exit(EXIT_SUCCESS);


default:  /* Parent - writes to pipe */
    close(fildes[0]);                       /* Read end is unused */
    write(fildes[1], "Hello world\n", 12);  /* Write data on pipe */
    close(fildes[1]);                       /* Child will see EOF */
    exit(EXIT_SUCCESS);
}
*/

fn main_nix() {
    // let mut x = 1;
    // println!("[main] pid: {}, x: {}", getpid(), x);
    // let fd = open("./nix.output", OFlag::O_CREAT | OFlag::O_WRONLY | OFlag::O_TRUNC, Mode::S_IRWXU).unwrap();
    // if let Err(e) = write(&fd, b"main\n") {
    //     println!("main error: {}", e);
    // }

    let (r, w) = pipe().unwrap();

    match unsafe { fork() } {
        Ok(ForkResult::Child) => {
            close(w).unwrap();
            let mut buf = [0; 100];
            read(r, &mut buf).unwrap();
            println!("child: {}", String::from_utf8_lossy(&buf));

            // println!("before closing stdout");
            // unsafe {
            //     close(1);
            // }
            // println!("after closing stdout");
            // match unsafe { fork() } {
            //     Ok(ForkResult::Child) => {
            //         println!("child child: {}", getpid());
            //     }
            //     Ok(ForkResult::Parent { child }) => {
            //         wait().unwrap();
            //         println!("parent child: {}", getpid());
            //     }
            //     Err(_) => println!("fork failed"),
            // }
            // execv(&c"/bin/ls", &[c"-l"]).unwrap();
            // x = 3;
            // if let Err(e) = write(&fd, b"child\n") {
            //     println!("child error: {}", e);
            // }
            // println!(
            //     "[child] pid: {}, parent pid: {}, x: {}",
            //     getpid(),
            //     getppid(),
            //     x
            // );
        }
        Ok(ForkResult::Parent { child }) => {
            close(r).unwrap();
            write(&w, b"hello\n").unwrap();
            close(w).unwrap();
            // wait().unwrap();
            // waitpid(child, None).unwrap();
            // println!("goodbye");
            // x = 2;
            // if let Err(e) = write(&fd, b"parent\n") {
            //     println!("parent error: {}", e);
            // }
            // println!("[parent] pid: {}, child pid: {}, x: {}", getpid(), child, x);
        }
        Err(_) => println!("fork failed"),
    }
}

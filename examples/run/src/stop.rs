//! Why a program stopped running.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// It called `exit` with this code.
    Exited(i32),
    /// Code run as a function returned to its caller, with this in `rax`.
    Returned(u64),
    /// It ran this many instructions without ending.
    StepLimit(u64),
    /// The instruction at `rip` could not run.
    Fault { rip: u64, fault: Fault },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    Unmapped {
        access: Access,
        address: u64,
    },
    Undecodable,
    /// An instruction, shown as its text, this interpreter does not run.
    Unsupported(String),
    DivideError,
    Breakpoint,
    Halt,
    UnknownSyscall(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
    Fetch,
}

impl Stop {
    /// It ended the way a program means to.
    pub const fn ended_normally(&self) -> bool {
        matches!(self, Self::Exited(0) | Self::Returned(_))
    }
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exited(code) => write!(f, "exited with code {code}"),
            Self::Returned(value) => write!(f, "returned {value} ({value:#x})"),
            Self::StepLimit(steps) => write!(f, "still running after {steps} instructions"),
            Self::Fault { rip, fault } => write!(f, "stopped at {rip:#x}: {fault}"),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unmapped { access, address } => {
                let verb = match access {
                    Access::Read => "reads",
                    Access::Write => "writes",
                    Access::Fetch => "runs code at",
                };
                write!(f, "{verb} unmapped address {address:#x}")
            }
            Self::Undecodable => f.write_str("no instruction decodes here"),
            Self::Unsupported(text) => write!(f, "`{text}` is not supported"),
            Self::DivideError => f.write_str("divides by zero or overflows"),
            Self::Breakpoint => f.write_str("breakpoint (int3)"),
            Self::Halt => f.write_str("hlt"),
            Self::UnknownSyscall(number) => write!(f, "syscall {number} is not supported"),
        }
    }
}

//! A program run until it ends, faults or reaches the step limit.

use crate::cpu::Cpu;
use crate::output::Output;
use crate::stop::Stop;

pub struct Outcome {
    pub output: Output,
    pub stop: Stop,
    /// Instructions run to the end, the one that exited included.
    pub steps: u64,
}

pub fn run(mut cpu: Cpu, step_limit: u64) -> Outcome {
    let stop = loop {
        if cpu.steps >= step_limit {
            break Stop::StepLimit(cpu.steps);
        }
        if let Err(stop) = cpu.step(step_limit - cpu.steps) {
            if matches!(stop, Stop::Exited(_)) {
                cpu.steps += 1;
            }
            break stop;
        }
    };
    Outcome {
        steps: cpu.steps,
        output: cpu.linux.output,
        stop,
    }
}

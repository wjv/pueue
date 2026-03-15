# Pueue (vendored fork)

> **This is a private, vendored fork of [pueue](https://github.com/Nukesor/pueue).**
> It adds job-based resource limits ("joblimits") to support HPC-style
> workloads on a single multi-core server. See the
> [Job Limits](#job-limits-fork-addition) section below for details.
>
> The upstream author considers pueue feature-complete and is unlikely to
> merge this patch. The fork is maintained as a minimal, localised change
> set to keep rebasing onto new upstream releases straightforward.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Pueue is a command-line task management tool for sequential and parallel execution of long-running tasks.

Simply put, it's a tool that **p**rocesses a q**ueue** of shell commands.
On top of that, there are a lot of convenient features and abstractions.

Since Pueue is not bound to any terminal, you can control your tasks from any terminal on the same machine.
The queue will be continuously processed, even if you no longer have any active ssh sessions.

- [Features](#features)
- [Job Limits (fork addition)](#job-limits-fork-addition)
- [Installation](#installation)
- [How to use it](#how-to-use-it)
- [Similar Projects](#similar-projects)
- [Design Goals](#design-goals)

## Features

- Scheduling
  - Add tasks as you go.
  - Run multiple tasks at once. You decide how many tasks should run concurrently.
  - Change the order of the scheduled tasks.
  - Specify dependencies between tasks.
  - Schedule tasks to run at a specific time.
- Process interaction
  - Easy output inspection.
  - Send input to running processes.
  - Pause/resume tasks, when you need some processing power right NOW!
- Task groups (multiple queues)
  - Each group can have several tasks running in parallel.
  - Pause/start tasks by a group.
- Background process execution
  - The `pueued` daemon runs in the background. No need to be logged in.
  - Commands are executed in their respective working directories.
  - The current environment variables are copied when adding a task.
  - Commands are run in a shell which allows the full feature set of shell coding.
- Consistency
  - The queue is always saved to disk and restored on kill/system crash.
  - Logs are persisted onto the disk and survive a crash.
- Miscellaneous
  - A callback hook to, for instance, set up desktop notifications.
  - JSON output for `log` and `status` if you want to display info about tasks in another program.
  - A `wait` subcommand to wait for specific tasks, a group (or everything) to finish.
- A lot more. Check the -h options for each subcommand for detailed options.
- Cross Platform
  - Linux is fully supported and battle-tested.
  - MacOS is fully supported and on par with Linux.
  - Windows is fully supported and working fine for quite a while.
- [Why should I use it](https://github.com/Nukesor/pueue/wiki/FAQ#why-should-i-use-it)
- [Advantages over Using a Terminal Multiplexer](https://github.com/Nukesor/pueue/wiki/FAQ#advantages-over-using-a-terminal-multiplexer)

## Job Limits (fork addition)

Upstream pueue lets you set `parallel_tasks` per group, but has no way to
express that different tasks consume different amounts of a shared resource
(e.g. CPU cores). This fork adds two features:

### Global job slot limit

Start the daemon with a maximum number of job slots:

```bash
pueued --jobs 8     # or -j 8
```

The daemon will only start a queued task when enough slots are free.
Omitting `--jobs` (or passing `0`) disables the limit entirely, preserving
upstream behaviour.

### Per-task slot requirements

Specify how many slots a task needs when adding it:

```bash
pueue add --jobs 4 'make -j4 myproject'   # consumes 4 of the 8 slots
pueue add --jobs 1 'gzip output.tar'      # consumes 1 slot (the default)
pueue add 'echo hello'                    # also consumes 1 slot (default)
```

Tasks that would exceed the global limit remain queued until enough slots
become available. The per-group `parallel_tasks` limit still applies on top
of the global limit.

### Example

```bash
# Allow up to 16 job slots globally
pueued --jobs 16

# A heavy build that needs 8 slots
pueue add -j 8 'make -j8 big_project'

# Two lighter tasks, 4 slots each
pueue add -j 4 'make -j4 lib_a'
pueue add -j 4 'make -j4 lib_b'

# This fifth task (4 slots) will wait until a running task finishes,
# since 8 + 4 + 4 = 16 slots are already in use.
pueue add -j 4 'make -j4 lib_c'
```

## What Pueue is **not**

Pueue is **not** designed to be a heavy-duty programmable (scriptable) task scheduler/executor.

The focus of `pueue` lies on human interaction, i.e. it's supposed to be used by a real person on some kind of OS.
See [the Design Goals section](#design-goals)

Due to this, the feature set of `pueue` and `pueued` as well as their implementation and architecture have been kept simple by design!
Even though it can be scripted to some degree, it hasn't been built for heavy-duty work like hundreds of tasks!

There's definitely the need for a complex task scheduler/executor with advanced API access and scheduling options, but this is the job for another project, as this is not what pueue has been built for.

## Installation

This is a vendored fork — install from source:

```bash
cargo build --release --workspace
```

The binaries will be at `target/release/pueue` and `target/release/pueued`.

For the upstream project's package manager installs, prebuilt binaries, and
`cargo install`, see the [upstream README](https://github.com/Nukesor/pueue#installation).

## How to Use it

Check the wiki to [get started](https://github.com/Nukesor/pueue/wiki/Get-started) :).

There are also detailed sections for (hopefully) every important feature:

- [Configuration](https://github.com/Nukesor/pueue/wiki/Configuration)
- [Groups](https://github.com/Nukesor/pueue/wiki/Groups)
- [Advanced usage](https://github.com/Nukesor/pueue/wiki/Advanced-usage)
- [Connect to remote](https://github.com/Nukesor/pueue/wiki/Connect-to-remote)

On top of that, there is a help option (-h) for all commands.

```text
Interact with the Pueue daemon

Usage: pueue [OPTIONS] [COMMAND]

Commands:
  add            Enqueue a task for execution.
                     There're many different options when scheduling a task.
                     Check the individual option help texts for more information.

                     Furthermore, please remember that scheduled commands are executed via your system shell.
                     This means that the command needs proper shell escaping.
                     The safest way to preserve shell escaping is to surround your command with quotes, for example:
                     pueue add 'ls $HOME && echo "Some string"'
  remove         Remove tasks from the list. Running or paused tasks need to be killed first
  switch         Switches the queue position of two commands. Only works on queued and stashed commands
  stash          Stashed tasks won't be automatically started. You have to enqueue them or start them by hand
  enqueue        Enqueue stashed tasks. They'll be handled normally afterwards
  start          Resume operation of specific tasks or groups of tasks.
                     By default, this resumes the default group and all its tasks.
                     Can also be used force-start specific tasks.
  restart        Restart failed or successful task(s).
                     By default, identical tasks will be created and enqueued, but it's possible to restart in-place.
                     You can also edit a few properties, such as the path and the command, before restarting.
  pause          Either pause running tasks or specific groups of tasks.
                     By default, pauses the default group and all its tasks.
                     A paused queue (group) won't start any new tasks.
  kill           Kill specific running tasks or whole task groups..
                     Kills all tasks of the default group when no ids or a specific group are provided.
  send           Send something to a task. Useful for sending confirmations such as 'y\n'
  edit           Edit the command, path or label of a stashed or queued task.
                     By default only the command is edited.
                     Multiple properties can be added in one go.
  group          Use this to add or remove groups.
                     By default, this will simply display all known groups.
  status         Display the current status of all tasks
  format-status  Accept a list or map of JSON pueue tasks via stdin and display it just like "pueue status".
                     A simple example might look like this:
                     pueue status --json | jq -c '.tasks' | pueue format-status
  log            Display the log output of finished tasks.
                     Only the last few lines will be shown by default.
                     If you want to follow the output of a task, please use the "follow" subcommand.
  follow         Follow the output of a currently running task. This command works like "tail -f"
  wait           Wait until tasks are finished.
                     By default, this will wait for all tasks in the default group to finish.
                     Note: This will also wait for all tasks that aren't somehow 'Done'.
                     Includes: [Paused, Stashed, Locked, Queued, ...]
  clean          Remove all finished tasks from the list
  reset          Kill all tasks, clean up afterwards and reset EVERYTHING!
  shutdown       Remotely shut down the daemon. Should only be used if the daemon isn't started by a service manager
  parallel       Set the amount of allowed parallel tasks
                     By default, adjusts the amount of the default group.
                     No tasks will be stopped, if this is lowered.
                     This limit is only considered when tasks are scheduled.
  completions    Generates shell completion files. This can be ignored during normal operations
  help           Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose...         Verbose mode (-v, -vv, -vvv)
      --color <COLOR>      Colorize the output; auto enables color output when connected to a tty [default: auto] [possible values: auto, never, always]
  -c, --config <CONFIG>    If provided, Pueue only uses this config file. This path can also be set via the "PUEUE_CONFIG_PATH" environment variable. The commandline option overwrites the environment variable!
  -p, --profile <PROFILE>  The name of the profile that should be loaded from your config file
  -h, --help               Print help
  -V, --version            Print version
```

## Design Goals

Pueue is designed to be a convenient helper tool for a single user.

It's supposed to work stand-alone and without any external integration.
The idea is to keep it simple and to prevent feature creep.

Also, **Pueue is considered feature-complete :tada:.**
All features that were planned have been added and only minor improvements, bug-fixes and regular maintenance work will get merged.

For the record, the following features weren't included as they're out of scope:

- Distributed task management/execution.
- Multi-user task management.
- Sophisticated task scheduling for optimal load balancing.
- Tight system integration or integration with external tools.
- Extensive scripting support. Scripting is possible, but pueue's focus is on human interaction.
  If you're adamant about programmatic interaction, take a look at the `pueue-lib` library, which provides proper API calls for `pueued` that provide full control over the daemon.
  However, keep in mind that `pueued` is a minimalistic task executor with relatively naive scheduling logic by design.

There seems to be the need for some project that satisfies all these points mentioned above, but that will be the job of another tool.
I very much encourage forking Pueue and I would love to see forks grow into other cool projects!

## Similar Projects

#### slurm

[Slurm](https://slurm.schedmd.com/overview.html) is a feature rich and widely used cluster management and scheduling system.
If you find yourself in the need for complex setups such as multiple worker pools or distributed nodes, slurm will be much better suited than Pueue.

#### GNU Parallel

A robust and featureful parallel processor with text-based joblog and n-retries. [GNU Parallel](https://www.gnu.org/software/parallel/parallel_tutorial.html) is able to scale to multi-host parallelization and has complex code to have deep integration across different tools and shells, as well as other advanced features. `Pueue` differentiates itself from GNU Parallel by focusing more on visibility across many different long running commands, and creating a central location for commands to be stored, rather than GNU Parallel's focus on chunking a specific task.

#### Pm2

[pm2](https://pm2.keymetrics.io/docs/usage/quick-start/) is a process management tool, whose focus is more on management of recurring and long-living tasks.
It seems to be quite mature and has a rich interface.

#### nq

A very lightweight job queue system which advertises no setup, maintenance, supervision, or otherwise long-running background processes. \
[Link to project](https://github.com/leahneukirchen/nq)

#### task-spooler

_task spooler_ is a Unix batch system where the tasks spooled run one after the other. \
Links to [ubuntu manpage](http://manpages.ubuntu.com/manpages/xenial/man1/tsp.1.html) and a [fork on Github](https://github.com/xenogenesi/task-spooler).
The original website seems to be down.

## Acknowledgements

Pueue is written by Arne Beer ([@Nukesor](https://github.com/Nukesor)) and
licensed under the MIT licence. See the
[upstream repository](https://github.com/Nukesor/pueue) for the original
project, its contributors, and its
[Architecture Guide](https://github.com/Nukesor/pueue/blob/main/docs/Architecture.md).

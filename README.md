# Pueue (vendored fork)

> The upstream author considers [Pueue](https://github.com/Nukesor/pueue) feature-complete and encourages forks for non-minor feature additions. This is such a fork.
>
> This fork adds *simple* resource management via the implementation of limited "job slots" to to support HPC-style workloads on a single multi-core server -- a case where [Slurm](https://slurm.schedmd.com) is overkill. See the [Job Limits](#job-limits-fork-addition) section below for details.
>
> *Note:* Some of this README was copied from the upstream project. Acknowledgements are at the end.
>
> -- *Software support team at the Ancient DNA Core Unit, Max Planck Institute for Evolutionary Anthropology*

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

## Features of upstream Pueue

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
  - Windows is fully supported and has been working fine for quite a while.
- [Why should I use it](https://github.com/Nukesor/pueue/wiki/FAQ#why-should-i-use-it)
- [Advantages over Using a Terminal Multiplexer](https://github.com/Nukesor/pueue/wiki/FAQ#advantages-over-using-a-terminal-multiplexer)

## Job Limits (fork addition)

Upstream Pueue lets you set `parallel_tasks` per group, but has no way to express that different tasks consume different amounts of a shared resource (e.g. CPU cores). This fork adds two features:

### Global job slot limit

Start the daemon with a maximum number of job slots:

```bash
pueued --jobs 8     # or -j 8
```

The daemon will only start a queued task when enough slots are free.  Omitting `--jobs` (or passing `0`) disables the limit entirely, preserving upstream behaviour.

### Per-task slot requirements

Specify how many slots a task needs when adding it:

```bash
pueue add --jobs 4 'make -j4 myproject'   # consumes 4 of the 8 slots
pueue add --jobs 1 'gzip output.tar'      # consumes 1 slot (the default)
pueue add 'echo hello'                    # also consumes 1 slot (default)
pueue add --jobs 0 'python poller.py'     # consumes no slots at all
```

Tasks that would exceed the global limit remain queued until enough slots
become available. The per-group `parallel_tasks` limit still applies on top
of the global limit.

A task can explicitly request zero slots with `--jobs 0`. This is useful
for lightweight orchestration tasks (e.g. polling scripts) that should not
count against the global limit.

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

### Visibility and editing

The `pueue status` table automatically shows a "Jobs" column when any task has a non-default slot count. It is also available in `pueue status --json` and via the query syntax (`columns=id,status,jobs,command`).

Job slots can be changed on queued or stashed tasks with `pueue edit`.

## Installation

This is a vendored fork — install from source:

```bash
cargo build --release --workspace
```

The binaries will be at `target/release/pueue` and `target/release/pueued`.

For the upstream project's package manager installs, prebuilt binaries, and `cargo install`, see the [upstream README](https://github.com/Nukesor/pueue#installation).

## How to Use it

Check the upstream wiki to [get started](https://github.com/Nukesor/pueue/wiki/Get-started) :).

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

## Acknowledgements

Pueue is written by Arne Beer ([@Nukesor](https://github.com/Nukesor)) and licensed under the MIT licence.

See the [upstream repository](https://github.com/Nukesor/pueue) for the original project, its contributors, and its [Architecture Guide](https://github.com/Nukesor/pueue/blob/main/docs/Architecture.md).

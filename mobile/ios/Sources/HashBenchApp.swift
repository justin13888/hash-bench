// Minimal runner for hash-bench on iOS.
//
// iOS cannot execute a bare CLI, so this app forwards its launch arguments to
// the Rust CLI (statically linked via mobile/ios/ffi) and exits with its
// status. `mobile/ios/bench.sh` installs it, launches it over USB with
// `devicectl … process launch --console … run --machine-id …`, streams the
// output, and copies Documents/results.json back to the Mac.
import SwiftUI

@main
struct HashBenchApp: App {
    @State private var status = "Starting…"

    var body: some Scene {
        WindowGroup {
            VStack(spacing: 16) {
                Text("hash-bench").font(.largeTitle).bold()
                Text(status).multilineTextAlignment(.center)
                Text("Keep this app in the foreground until it exits.")
                    .font(.footnote).foregroundStyle(.secondary)
            }
            .padding()
            .task { await start() }
        }
    }

    @MainActor
    private func start() async {
        // Prevent auto-lock from backgrounding (and suspending) the run.
        UIApplication.shared.isIdleTimerDisabled = true
        // `devicectl --console` only bridges stdout; the CLI logs progress to
        // stderr, so merge the two.
        dup2(STDOUT_FILENO, STDERR_FILENO)

        var args = Array(CommandLine.arguments.dropFirst())
        guard !args.isEmpty else {
            status = "No arguments.\nLaunch this app with mobile/ios/bench.sh."
            return
        }
        if args.first == "run" && !args.contains("--output") {
            let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            args += ["--output", docs.appendingPathComponent("results.json").path]
        }
        status = "Running: \(args.joined(separator: " "))"

        let code = await Task.detached(priority: .userInitiated) {
            runCLI(["hash-bench"] + args)
        }.value
        exit(code)
    }
}

/// Call the Rust CLI with C-style argv.
private func runCLI(_ args: [String]) -> Int32 {
    let cStrings = args.map { strdup($0) }
    defer { cStrings.forEach { free($0) } }
    let argv = cStrings.map { UnsafePointer<CChar>($0) }
    return argv.withUnsafeBufferPointer { buf in
        hash_bench_main(Int32(args.count), buf.baseAddress)
    }
}

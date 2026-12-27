---
name: Vibelight cleanup for Runvil Agent
overview: Correct the 47 findings from the December 27 Vibelight snapshot. Keep each numbered finding independently reviewable with its test or documentation.
todos:
  - id: auth
    content: Cover both OAuth entry points, the provider interface and console storage.
  - id: service
    content: Make discovery, shutdown, installation and removal predictable.
  - id: host
    content: Keep startup policy, journal facts, cancellation and file grants consistent.
  - id: mcp
    content: Preserve completed jobs, check inputs and distinguish failure before and after submission.
  - id: cli
    content: Align command parsing, inspection, exit status and reference help.
  - id: verify
    content: Verify the combined workspace and each platform in CI.
---

# Vibelight cleanup for Runvil Agent

This execution copy keeps the inventory numbers from the review of `agent_auth`, `agent_host`, `agent_mcp`, `agent_service` and `runvil`. The build checks remain constraints on every change. Recheck each proposed mechanism against the code and its callers.

## Authentication

- 1. Bound concurrent browser callback reads. Keep the login deadline and cancellation effective during exchange. Check the method and host and report storage failure to the browser.
- 13. Give the console time to return a useful response after a stalled exchange.
- 24. Keep OAuth mock endpoints in tests and let callers lend the store to the console.
- 27. Expose the provider kind through the authentication facade.
- 29. Return piped input without its line ending, preserving spaces.
- 36. Select asset handling by provider kind and reuse the validated base URL. Keep provider-specific probe semantics.
- 37. Move blocking console storage work off the executor, share lookup errors and remove unused registry state.
- 45. Document model ordering, inconclusive verification and keyless discovery.

## Service lifecycle

- 2. Bound retries when a stale lock cannot be removed.
- 4. Check daemon identity and distinguish a rejected shutdown from an absent process. Keep discovery data on rejection.
- 9. Reject installation before changing a busy daemon. Reconcile idle instances, restart installed services and wait for readiness. Reject unsupported custom Windows service directories.
- 10. Normalize port zero for persistent installs. Preserve ephemeral ports for transient launches and report them accurately.
- 11. Validate rate and idle settings before side effects and share the default idle interval.
- 25. Remove redundant public helpers. Report actual removal failures while supporting absent services and headless systems.
- 39. Share uninstall ordering and file cleanup across platforms.
- 43. Share loopback URL construction and keep platform rename paths explicit.
- 46. Document the 15 second acquisition deadline, 30 second stale age and retry after a crash.

## Execution host

- 5. Reject contradictory startup modes and document how per-run model choices work.
- 6. Seed separate redactors for each request with startup values before early failures, progress and inspection. Preserve original explicit exports.
- 7. Check file grants on every construction path, preserve manifest diagnostics and test nested directories on Windows and Unix.
- 8. Record the effective plugin policy. Accept default and matching requests. Allow compatible replay with truthful metadata while retaining roster and permission checks.
- 19. Check recording arguments at the public entry points and document partial export recovery.
- 20. Preserve structured plugin facts for runtime errors as well as parse errors.
- 26. Honor preexisting cancellation before journal or trace writes. Document explicit cancellation and completion during cleanup.
- 31. Share the stateless plugin list and remove obsolete help loading. Preserve distinct started and unstarted plugin sets.
- 32. Classify plugin loading failures consistently during replay startup.
- 33. Remove circular dependencies around the shared runtime while retaining the public facade.
- 44. Remove the unused host error dependency and verify the lockfile.

## MCP daemon and bridge

- 3. Measure idleness from the later of the last request and job completion. Reject zero idle intervals.
- 12. Signal shutdown when the server handle or foreground future is dropped. Preserve the explicit wait for cleanup.
- 14. Distinguish unavailable daemons from lost replies. Recommend receipt lookup only for potentially submitted work. Treat daemon transport failures as runtime errors.
- 18. Write RFC 3339 startup timestamps and keep existing discovery files readable.
- 21. Check bridge URLs and launch rates before starting the transport.
- 22. Use environment-backed discovery when the keyring is disabled. Keep storage marked disabled and honor requests to skip discovery.
- 23. Report unknown model providers as usage errors in both interfaces.
- 28. Match the effective port when checking a loopback host.
- 34. Return help errors to tools and resources without a JSON round trip.
- 38. Share diagnostic payload construction and check output schema coverage for every operation.

## CLI

- 15. Keep verification rows on standard output and return exit 3 with a diagnostic for failed probes even in JSON mode.
- 16. Honor shared flags before and after subcommands, reject irrelevant combinations and require a role for clearing.
- 17. Restrict step to stepping. Keep breakpoint selectors on run, replay and continue.
- 30. Show focused archive views before recovery and export footers. Handle missing optional fields.
- 35. Keep usage error conversion with the command parser.
- 40. Centralize terminal error rendering and remove redundant result wrapping.
- 41. Keep interactive retries limited to fresh setup failures.
- 42. Share positional argument rules between parsing and help without merging path resolution policies.
- 47. Document relative path resolution, output streams and the daemon command module.

## Verification

Use temporary stores, loopback fixtures and isolated run directories. Verify error outcomes, retry effects and compatibility with existing recordings. Run the checks in `AGENTS.md`, including the sibling workspace checks for shared interfaces. Recheck the four reported module cycles after integration. Keep the fork and upstream history linear and land only the reviewed revision after CI and review.

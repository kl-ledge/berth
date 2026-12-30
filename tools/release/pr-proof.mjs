// Whether a pull request run of a workflow already proved a commit of main, so that nothing has to
// test the same files again: main's own push (main-tested.mjs) and release.yml (wait-for-ci.sh).
//
// A pull request run tests the merge of the pull request's head into main as main was then. Its
// workflow uploads an artifact `tested-tree-<tree>` naming the tree it tested. The commit is
// proved when a run on the head it brings in succeeded, from this repository, with the commit's
// own tree: then the files tested are the files released, whatever main was when the run started.
// Berth squashes its pull requests, so that head is not a parent of the commit: GitHub says which
// pull request made it. Anything else, a GitHub that does not answer included, proves nothing,
// and the jobs run.
//
// Usage: GH_TOKEN=… GITHUB_REPOSITORY=owner/name node tools/release/pr-proof.mjs <workflow> <commit>
// Exits 0 with the run that proves it, 1 with why none does. In a workflow, the step's output
// `run` is that run's id.
// From Hold's tools/release/pr-proof.mjs, adapted for squashed pull requests.

import { execFileSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const OBJECT_ID = /^[0-9a-f]{40}([0-9a-f]{24})?$/;

/**
 * The head of the pull request a commit brings in: the second parent of a merge (GitHub's trial
 * merge of an open one), or, for a squash, the head of the pull request GitHub merged as it.
 */
function headOf(api, { repository, commit, parents }) {
  if (parents.length === 2) return parents[1].sha;
  if (parents.length !== 1) return undefined;
  const pulls = api(`repos/${repository}/commits/${commit}/pulls`) ?? [];
  return pulls.find((p) => p.merged_at && p.merge_commit_sha === commit && p.base?.ref === "main")?.head?.sha;
}

/**
 * The pull request run of `workflow` that proves `commit`: `{ run, url, says }`, or `{ says }`
 * alone when none does. `api(path)` answers a GitHub REST path with its JSON, or throws.
 */
export function proof(api, { repository, workflow, commit }) {
  try {
    const c = api(`repos/${repository}/commits/${commit}`);
    const tree = c?.commit?.tree?.sha;
    if (!OBJECT_ID.test(tree ?? "")) return { says: `no proof: no tree for ${commit}` };
    const head = headOf(api, { repository, commit, parents: c.parents ?? [] });
    if (head === undefined) return { says: `no proof: no merged pull request made ${commit}` };
    const runs =
      api(`repos/${repository}/actions/workflows/${workflow}/runs?head_sha=${head}&event=pull_request&status=success&per_page=20`)?.workflow_runs ??
      [];
    for (const run of runs) {
      const passed = run.status === "completed" && run.conclusion === "success";
      if (!passed || run.head_sha !== head || run.head_repository?.full_name !== repository) continue;
      const names = (api(`repos/${repository}/actions/runs/${run.id}/artifacts?per_page=100`)?.artifacts ?? []).map((a) => a.name);
      if (names.includes(`tested-tree-${tree}`)) {
        return { run: run.id, url: run.html_url, says: `pull request run ${run.html_url} tested the same tree ${tree}` };
      }
    }
    return { says: `no pull request run tested tree ${tree} of ${commit}` };
  } catch (e) {
    return { says: `no proof: ${e.message.trim()}` };
  }
}

/** A GitHub REST path's JSON, asked with the `gh` command. */
export function gh(path) {
  return JSON.parse(execFileSync("gh", ["api", path], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [workflow, commit] = process.argv.slice(2);
  const repository = process.env.GITHUB_REPOSITORY;
  if (!workflow || !commit || !repository) {
    console.error("usage: GITHUB_REPOSITORY=owner/name node tools/release/pr-proof.mjs <workflow> <commit>");
    process.exit(2);
  }
  const p = proof(gh, { repository, workflow, commit });
  console.log(p.says);
  if (p.run !== undefined && process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `run=${p.run}\n`);
  process.exit(p.run === undefined ? 1 : 0);
}

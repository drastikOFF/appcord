import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import { renderStatuses } from "./navigation";
import { notify } from "./notice";
import { state } from "./state";
import type { Config } from "./types";

/** Runs a command that returns the new config. Tells whether it worked. */
export async function changeConfig(
    command: string,
    args: InvokeArgs,
): Promise<boolean>
{
    try {
        state.config = await invoke<Config>(command, args);
        return true;
    } catch (error) {
        notify(String(error));
        return false;
    } finally {
        renderStatuses();
    }
}

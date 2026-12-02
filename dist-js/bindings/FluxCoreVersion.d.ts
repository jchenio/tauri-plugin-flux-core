import type { JsonValue } from "./serde_json/JsonValue";
/**
 * flux_core version
 */
export type FluxCoreVersion = {
    meta: boolean;
    version: string;
} & ({
    [key in string]: number | string | boolean | Array<JsonValue> | {
        [key in string]: JsonValue;
    } | null;
});

<script lang="ts">
  import { api, type BuilderDetail, type OptionDef, type ResolvedOption } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { attempt } from "../lib/toast.svelte";
  import Icon from "./Icon.svelte";

  let { d, id, changed }: { d: BuilderDetail; id: string; changed: () => void } = $props();

  const view = $derived(d.options);
  const defs = $derived(d.def.options);

  function resolved(o: OptionDef): ResolvedOption | undefined {
    return view.values.find((v) => v.id === o.id);
  }
  const visible = $derived(defs.filter((o) => resolved(o)?.active));
  const automatic = (o: OptionDef) => o.default === "auto";
  const labelOf = (o: OptionDef, value: string) => o.choices.find((c) => c.value === value)?.label ?? value;

  async function pick(o: OptionDef, value: string | null) {
    await attempt(() => api.setOption(id, o.id, value));
    changed();
  }
  async function pickGpu(e: Event) {
    const v = (e.currentTarget as HTMLSelectElement).value;
    await attempt(() => api.setGpu(v === "" ? null : v));
    changed();
  }
</script>

<section class="card options">
  <div class="row head">
    <h3>{t("Options")}</h3>
    <div class="spacer"></div>
    <label class="gpu dim small">
      {t("Graphics card")}
      <select onchange={pickGpu} value={view.gpu_override ?? ""}>
        <option value="">{t("Detected")}{view.detected.length ? ` (${view.gpu || "?"})` : ""}</option>
        {#each view.classes as c (c.id)}
          <option value={c.id}>{c.label}</option>
        {/each}
      </select>
    </label>
  </div>

  {#each visible as o (o.id)}
    {@const r = resolved(o)!}
    <div class="opt">
      <div class="name">
        <b>{o.label}</b>
        {#if r.source === "auto"}<span class="tag" title={t("Chosen automatically for your graphics card")}>{t("auto")}</span>{/if}
      </div>
      {#if o.description}<div class="dim small">{o.description}</div>{/if}
      <div class="choices">
        {#if automatic(o)}
          <button class="seg" class:on={r.source !== "chosen"} onclick={() => pick(o, null)}>
            {t("Automatic")}{r.source !== "chosen" ? ` · ${labelOf(o, r.value)}` : ""}
          </button>
        {/if}
        {#each o.choices as c (c.value)}
          <button class="seg" class:on={r.source === "chosen" ? r.value === c.value : !automatic(o) && r.value === c.value} onclick={() => pick(o, c.value)}>
            {c.label}
          </button>
        {/each}
      </div>
    </div>
  {/each}

  {#if view.variant}
    <div class="dim small summary"><Icon name="gamepad" size={12} /> {view.variant}</div>
  {/if}
</section>

<style>
  .options {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .head h3 {
    margin: 0;
  }
  .gpu {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .gpu select {
    padding: 4px 8px;
    font-size: 12.5px;
  }
  .opt {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tag {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--accent-2);
    border: 1px solid var(--line-2);
    border-radius: 6px;
    padding: 1px 6px;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .seg {
    padding: 5px 11px;
    font-size: 12.5px;
    border-radius: 8px;
    border: 1px solid var(--line-2);
    background: var(--bg-2);
    color: var(--muted);
    cursor: pointer;
  }
  .seg:hover {
    color: var(--text);
  }
  .seg.on {
    color: var(--text);
    border-color: var(--accent);
    background: rgba(124, 92, 255, 0.16);
  }
  .summary {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>

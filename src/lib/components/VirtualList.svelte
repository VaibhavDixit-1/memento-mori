<script lang="ts" generics="T">
  import type { Snippet } from 'svelte';
  import { listWindow } from '$lib/core/list-window';
  let { items, rowHeight = 48, height = 420, renderRow }: { items: readonly T[]; rowHeight?: number; height?: number; renderRow: Snippet<[T, number]> } = $props();
  let scrollTop = $state(0);
  const overscan = 8;
  let windowRange = $derived(listWindow(items.length, scrollTop, height, rowHeight, overscan));
  let start = $derived(windowRange.start);
  let end = $derived(windowRange.end);
  let visible = $derived(items.slice(start, end));
</script>
<div class="viewport" style:height="{height}px" onscroll={(event) => scrollTop = event.currentTarget.scrollTop}>
  <div style:height="{items.length * rowHeight}px" class="spacer">
    <div class="rows" style:transform="translateY({start * rowHeight}px)">
      {#each visible as item, index (start + index)}
        <div class="row" style:height="{rowHeight}px">{@render renderRow(item, start + index)}</div>
      {/each}
    </div>
  </div>
</div>
<style>
.viewport{overflow:auto;contain:strict;overscroll-behavior:contain}.spacer{position:relative}.rows{position:absolute;inset:0 0 auto;will-change:transform}.row{display:flex;align-items:center}
</style>

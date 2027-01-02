<!--
SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama

SPDX-License-Identifier: MIT OR Apache-2.0
-->

<script lang="ts">
  let { size = "1.15em", label = "up2down" }: { size?: string; label?: string } =
    $props();
</script>

<span
  class="inline-flex h-full items-center gap-[0.3em] whitespace-nowrap leading-none"
>
  <img
    src="/logo/up2down-mark.svg"
    alt=""
    width="512"
    height="512"
    class="dark:hidden"
    style="height: {size}; width: auto;"
  /><img
    src="/logo/up2down-mark-dark.svg"
    alt=""
    width="512"
    height="512"
    class="hidden dark:inline"
    style="height: {size}; width: auto;"
  />{label}</span
>

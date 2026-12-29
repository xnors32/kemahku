<script>
  import { invoke } from '@tauri-apps/api/core'
  import Master from './lib/Master.svelte'
  import Sewa from './lib/Sewa.svelte'
  let user = $state(null), tab = $state('Dashboard'), pesan = $state('')
  let username = $state(''), password = $state('')
  async function masuk(e) {
    e.preventDefault()
    try { user = await invoke('login', { username, password }); password = ''; pesan = '' }
    catch (x) { pesan = x }
  }
  async function keluar() { await invoke('logout'); user = null; tab = 'Dashboard' }
</script>

{#if !user}
  <form onsubmit={masuk} class="mx-auto mt-32 flex w-80 flex-col gap-3">
    <h1 class="text-4xl font-black text-pinus">KemahKu</h1>
    <p>Penyewaan alat camping</p>
    <input placeholder="Username" bind:value={username} required />
    <input type="password" placeholder="Password" bind:value={password} required />
    <button>Masuk</button>
    <p class="text-red-700">{pesan}</p>
  </form>
{:else}
  <div class="flex min-h-screen">
    <nav class="flex w-48 flex-col gap-1 bg-pinus p-3 text-white">
      <b class="mb-3 text-2xl">KemahKu</b>
      {#each ['Dashboard', 'Sewa baru', 'Pengembalian', ...(user.peran === 'admin' ? ['Master data'] : [])] as t}
        <button class={['text-left', tab === t && 'bg-api! text-slate-900!']} onclick={() => (tab = t)}>{t}</button>
      {/each}
      <span class="mt-auto text-sm">{user.nama} ({user.peran})</span>
      <button onclick={keluar}>Keluar</button>
    </nav>
    <main class="flex-1 overflow-auto p-6">
      {#if tab === 'Master data'}<Master />
      {:else}{#key tab}<Sewa {tab} />{/key}{/if}
    </main>
  </div>
{/if}

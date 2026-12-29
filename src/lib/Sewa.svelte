<script>
  import { invoke } from '@tauri-apps/api/core'
  let { tab } = $props()
  let alat = $state([]), pelanggan = $state([]), aktif = $state([]), biaya = $state([])
  let idPelanggan = $state(), tempo = $state(''), jumlah = $state({}), kembali = $state({}), pesan = $state('')
  const rp = (n) => 'Rp' + Number(n).toLocaleString('id-ID')
  const daftar = (jenis) => invoke('daftar', { jenis })
  async function muat() {
    ;[alat, pelanggan, aktif, biaya] = await Promise.all(['alat', 'pelanggan', 'aktif', 'biaya'].map(daftar))
  }
  muat().catch((e) => (pesan = e))
  async function jalankan(cmd, args, sukses) {
    try { await invoke(cmd, args); pesan = sukses; jumlah = {}; kembali = {}; await muat() }
    catch (e) { pesan = e }
  }
  function sewa() {
    const items = Object.entries(jumlah).filter(([, n]) => n > 0).map(([id, n]) => ({ id_alat: +id, jumlah: n }))
    jalankan('buat_sewa', { id_pelanggan: idPelanggan, jatuh_tempo: tempo, items }, 'Sewa tersimpan')
  }
</script>

<h2 class="mb-4">{tab}</h2>
<p class="mb-3 font-medium text-pinus" role="status">{pesan}</p>

{#if tab === 'Sewa baru'}
  <div class="mb-4 flex gap-3">
    <select bind:value={idPelanggan}>
      <option value={undefined} disabled>Pilih pelanggan</option>
      {#each pelanggan as p}<option value={p.id_pelanggan}>{p.nama} ({p.no_hp})</option>{/each}
    </select>
    <label>Kembali <input type="date" bind:value={tempo} /></label>
  </div>
  <table><thead><tr><th>Alat</th><th>Harga/hari</th><th>Stok</th><th>Jumlah</th></tr></thead><tbody>
    {#each alat as a}
      <tr><td>{a.nama_alat}</td><td>{rp(a.harga_per_hari)}</td><td>{a.stok_tersedia}</td>
        <td><input type="number" min="0" max={a.stok_tersedia} class="w-24" bind:value={jumlah[a.id_alat]} /></td></tr>
    {/each}
  </tbody></table>
  <button class="mt-4" disabled={!idPelanggan || !tempo || !Object.values(jumlah).some((n) => n > 0)} onclick={sewa}>Simpan sewa</button>
{:else}
  {#if tab === 'Dashboard'}
    <p class="mb-4 text-lg">
      <b>{alat.reduce((t, a) => t + a.stok_tersedia, 0)}</b> unit tersedia,
      <b>{new Set(aktif.map((r) => r.id_sewa)).size}</b> sewa aktif,
      <b class="text-red-700">{new Set(aktif.filter((r) => r.terlambat).map((r) => r.id_sewa)).size}</b> terlambat
    </p>
  {/if}
  <table><thead><tr><th>No. sewa</th><th>Pelanggan</th><th>Alat</th><th>Sisa</th><th>Jatuh tempo</th>{#if tab === 'Pengembalian'}<th>Kembalikan</th>{/if}</tr></thead><tbody>
    {#each aktif as r (`${r.id_sewa}-${r.id_alat}`)}
      {@const k = `${r.id_sewa}-${r.id_alat}`}
      <tr class={r.terlambat ? 'text-red-700' : ''}><td>{r.id_sewa}</td><td>{r.nama}</td><td>{r.nama_alat}</td><td>{r.sisa}</td>
        <td>{r.jatuh_tempo}{r.terlambat ? ' (terlambat)' : ''}</td>
        {#if tab === 'Pengembalian'}<td class="flex gap-2">
          <input type="number" min="1" max={r.sisa} class="w-20" bind:value={kembali[k]} />
          <button disabled={!kembali[k]} onclick={() => jalankan('kembalikan', { id_sewa: r.id_sewa, id_alat: r.id_alat, jumlah: kembali[k] }, 'Pengembalian tersimpan')}>Simpan</button>
        </td>{/if}</tr>
    {:else}<tr><td colspan="6">Belum ada sewa aktif.</td></tr>{/each}
  </tbody></table>
  {#if tab === 'Dashboard'}
    <h2 class="mt-6 mb-2">Biaya sewa</h2>
    <table><thead><tr><th>No. sewa</th><th>Tanggal</th><th>Jatuh tempo</th><th>Total</th></tr></thead><tbody>
      {#each biaya as b}<tr><td>{b.id_sewa}</td><td>{b.tgl_sewa}</td><td>{b.jatuh_tempo}</td><td>{rp(b.total_biaya)}</td></tr>{/each}
    </tbody></table>
  {/if}
{/if}

<script>
  import { invoke } from '@tauri-apps/api/core'
  const skema = {
    alat: ['kode', 'nama_alat', 'id_kategori', 'id_merek', 'harga_per_hari', 'stok_total'],
    kategori: ['nama_kategori'], merek: ['nama_merek'],
    pelanggan: ['no_hp', 'nama', 'alamat'],
    pengguna: ['username', 'password', 'nama', 'peran'],
  }
  let jenis = $state('alat'), rows = $state([]), ref = $state({}), form = $state({}), id = $state(null), pesan = $state('')
  async function muat(j) {
    const [r, kategori, merek] = await Promise.all([j, 'kategori', 'merek'].map((x) => invoke('daftar', { jenis: x })))
    rows = r
    ref = { id_kategori: kategori.map((k) => [k.id_kategori, k.nama_kategori]), id_merek: merek.map((m) => [m.id_merek, m.nama_merek]), peran: [['admin', 'admin'], ['kasir', 'kasir']] }
  }
  function pilih(j) { jenis = j; rows = []; form = {}; id = null; pesan = ''; muat(j).catch((e) => (pesan = e)) }
  pilih('alat')
  async function simpan(e) {
    e.preventDefault()
    try { await invoke('simpan', { jenis, id, data: $state.snapshot(form) }); pilih(jenis); pesan = 'Data tersimpan' }
    catch (x) { pesan = x }
  }
  const label = (f) => f.replace('id_', '').replaceAll('_', ' ')
  const tampil = (f, v) => ref[f]?.find((o) => o[0] === v)?.[1] ?? v
</script>

<h2 class="mb-3">Master data</h2>
<div class="mb-4 flex gap-2">{#each Object.keys(skema) as j}<button class={jenis === j ? 'ring-4 ring-api' : ''} onclick={() => pilih(j)}>{j}</button>{/each}</div>
<form onsubmit={simpan} class="mb-4 flex flex-wrap gap-2">
  {#each skema[jenis] as f}
    {#if ref[f]}
      <select bind:value={form[f]} required><option value={undefined} disabled>{label(f)}</option>{#each ref[f] as [v, t]}<option value={v}>{t}</option>{/each}</select>
    {:else}
      <input placeholder={label(f)} bind:value={form[f]} type={f === 'password' ? 'password' : /harga|stok/.test(f) ? 'number' : 'text'} min="0" required={f !== 'password' || !id} />
    {/if}
  {/each}
  <button>{id ? 'Simpan perubahan' : 'Tambah'}</button>
  {#if id}<button type="button" onclick={() => pilih(jenis)}>Batal</button>{/if}
</form>
<p class="mb-2 text-pinus" role="status">{pesan}</p>
<table><thead><tr>{#each skema[jenis].filter((f) => f !== 'password') as f}<th>{label(f)}</th>{/each}<th></th></tr></thead><tbody>
  {#each rows as r}
    <tr>{#each skema[jenis].filter((f) => f !== 'password') as f}<td>{tampil(f, r[f])}</td>{/each}
      <td><button onclick={() => { form = { ...r }; id = r[`id_${jenis}`] }}>Ubah</button></td></tr>
  {/each}
</tbody></table>

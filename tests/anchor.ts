import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import type { BarberiaUt } from "../target/types/barberia_ut";
describe("barberia_ut", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.BarberiaUt as anchor.Program<BarberiaUt>;
  
  anchor.setProvider(anchor.AnchorProvider.env());
  const program = anchor.workspace.BarberiaUt as any;

  it("CRUD de Barbería con PDA", async () => {
    const nombre = "Cinthya";
    const [citaPDA, _] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from(nombre), program.provider.publicKey.toBuffer()],
      program.programId
    );

    // 1. CREATE
    await program.methods
      .agendarCita(nombre, "Corte Low Fade")
      .accounts({
        cita: citaPDA,
        barbero: program.provider.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
    console.log("Cita creada");

    // 2. UPDATE
    await program.methods
      .cambiarServicio("Corte + Barba")
      .accounts({
        cita: citaPDA,
        barbero: program.provider.publicKey,
      })
      .rpc();
    console.log("Servicio actualizado");

    // 3. DELETE
    await program.methods
      .finalizarCita()
      .accounts({
        cita: citaPDA,
        barbero: program.provider.publicKey,
      })
      .rpc();
    console.log("Cuenta cerrada");
  });
});

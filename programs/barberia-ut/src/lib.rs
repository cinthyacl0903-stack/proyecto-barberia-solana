use anchor_lang::prelude::*;

// Asegúrate de que este ID coincida con el de tu pestaña "Deploy"
declare_id!("6eGmcyrWhcWiNHo4LkqLr44kcTXtHnEPRTcojjw6MM3v");

#[program]
pub mod barberia_ut {
    use super::*;

    pub fn agendar_cita(
        ctx: Context<AgendarCita>,
        nombre_cliente: String,
        servicio: String,
    ) -> Result<()> {
        let cita = &mut ctx.accounts.cita;
        cita.cliente_nombre = nombre_cliente;
        cita.servicio = servicio;
        cita.barbero = *ctx.accounts.barbero.key;
        Ok(())
    }

    pub fn cambiar_servicio(ctx: Context<ActualizarCita>, nuevo_servicio: String) -> Result<()> {
        let cita = &mut ctx.accounts.cita;
        cita.servicio = nuevo_servicio;
        Ok(())
    }

    pub fn finalizar_cita(_ctx: Context<FinalizarCita>) -> Result<()> {
        msg!("Cita finalizada con éxito.");
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(nombre_cliente: String)]
pub struct AgendarCita<'info> {
    #[account(
        init, 
        payer = barbero, 
        space = 8 + 40 + 40 + 32,
        seeds = [nombre_cliente.as_bytes(), barbero.key().as_ref()], 
        bump
    )]
    pub cita: Account<'info, Cita>,
    #[account(mut)]
    pub barbero: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ActualizarCita<'info> {
    #[account(mut)]
    pub cita: Account<'info, Cita>,
    pub barbero: Signer<'info>,
}

#[derive(Accounts)]
pub struct FinalizarCita<'info> {
    #[account(mut, close = barbero)]
    pub cita: Account<'info, Cita>,
    #[account(mut)]
    pub barbero: Signer<'info>,
}

#[account]
pub struct Cita {
    pub cliente_nombre: String,
    pub servicio: String,
    pub barbero: Pubkey,
}

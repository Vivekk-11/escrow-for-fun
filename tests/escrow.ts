import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Escrow } from "../target/types/escrow";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAccount,
  createMint,
  getAccount,
  getAssociatedTokenAddressSync,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { assert } from "chai";

describe("escrow", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.escrow as Program<Escrow>;
  const payer = provider.wallet as anchor.Wallet;

  let mintA: PublicKey;
  let mintB: PublicKey;
  let userA: Keypair;
  let userB: Keypair;
  let userAAta: PublicKey;
  let userBAta: PublicKey;
  let userAAtaMintB: PublicKey;
  let userBAtaMintA: PublicKey;
  let escrowPda: PublicKey;
  let vaultA: PublicKey;
  let vaultB: PublicKey;
  const escrowName = "my-escrow";
  const amount = new anchor.BN(500000);

  before(async () => {
    userA = Keypair.generate();
    userB = Keypair.generate();

    const airdropSig = await provider.connection.requestAirdrop(
      userA.publicKey,
      10 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdropSig);

    mintA = await createMint(
      provider.connection,
      payer.payer,
      payer.publicKey,
      null,
      6
    );

    mintB = await createMint(
      provider.connection,
      payer.payer,
      payer.publicKey,
      null,
      6
    );

    userAAta = await createAccount(
      provider.connection,
      payer.payer,
      mintA,
      userA.publicKey
    );

    await mintTo(
      provider.connection,
      payer.payer,
      mintA,
      userAAta,
      payer.publicKey,
      1_000_000
    );

    userBAta = await createAccount(
      provider.connection,
      payer.payer,
      mintB,
      userB.publicKey
    );

    await mintTo(
      provider.connection,
      payer.payer,
      mintB,
      userBAta,
      payer.publicKey,
      1_000_000
    );

    [escrowPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("escrow"),
        userA.publicKey.toBuffer(),
        Buffer.from(escrowName),
      ],
      program.programId
    );

    vaultA = getAssociatedTokenAddressSync(mintA, escrowPda, true);

    vaultB = getAssociatedTokenAddressSync(mintB, escrowPda, true);

    userAAtaMintB = await createAccount(
      provider.connection,
      payer.payer,
      mintB,
      userA.publicKey
    );

    userBAtaMintA = await createAccount(
      provider.connection,
      payer.payer,
      mintA,
      userB.publicKey
    );
  });

  it("Is initialized!", async () => {
    await program.methods
      .initialize(escrowName, amount)
      .accounts({
        signer: userA.publicKey,
        userA: userA.publicKey,
        userB: userB.publicKey,
        mintA,
        mintB,
      })
      .signers([userA])
      .rpc();

    const escrowAccount = await program.account.escrow.fetch(escrowPda);

    assert.ok(escrowAccount.mintA.equals(mintA));
    assert.ok(escrowAccount.mintB.equals(mintB));
    assert.ok(escrowAccount.userA.equals(userA.publicKey));
    assert.ok(escrowAccount.userB.equals(userB.publicKey));
    assert.ok(escrowAccount.vaultA.equals(vaultA));
    assert.ok(escrowAccount.vaultB.equals(vaultB));

    const vaultAAccount = await getAccount(provider.connection, vaultA);

    assert.equal(vaultAAccount.amount.toString(), "500000");

    const userAAtAAccount = await getAccount(provider.connection, userAAta);

    assert.equal(userAAtAAccount.amount.toString(), "500000");
  });

  it("Fund Transfer", async () => {
    await program.methods
      .fundTransfer(escrowName, amount)
      .accountsStrict({
        signer: userB.publicKey,
        mintA,
        mintB,
        userA: userA.publicKey,
        userAAta,
        userAAtaMintB,
        userBAta,
        userBAtaMintA,
        vaultA,
        vaultB,
        escrow: escrowPda,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .signers([userB])
      .rpc();

    const userAAtaMintBAccount = await getAccount(
      provider.connection,
      userAAtaMintB
    );
    const userBAtaMintAAccount = await getAccount(
      provider.connection,
      userBAtaMintA
    );

    assert.equal(userAAtaMintBAccount.amount.toString(), "500000");
    assert.equal(userBAtaMintAAccount.amount.toString(), "500000");

    try {
      await getAccount(provider.connection, vaultA);
      assert.fail("VaultA should be closed");
    } catch (error) {
      assert.ok(error.toString().includes("TokenAccountNotFoundError"));
    }

    try {
      await getAccount(provider.connection, vaultB);
      assert.fail("VaultB should be closed");
    } catch (error) {
      assert.ok(error.toString().includes("TokenAccountNotFoundError"));
    }

    try {
      await program.account.escrow.fetch(escrowPda);
      assert.fail("Escrow should be closed, brother!!");
    } catch (error) {
      assert.ok(error.toString().includes("Account does not exist"));
    }
  });

  it("Cancel transfer!", async () => {
    await program.methods
      .initialize(escrowName, amount)
      .accounts({
        signer: userA.publicKey,
        userA: userA.publicKey,
        userB: userB.publicKey,
        mintA,
        mintB,
      })
      .signers([userA])
      .rpc();

    await program.methods
      .cancel(escrowName)
      .accounts({ signer: userA.publicKey, mintA, mintB })
      .signers([userA])
      .rpc();

    const userAAtAAccount = await getAccount(provider.connection, userAAta);

    assert.equal(userAAtAAccount.amount.toString(), "500000");

    try {
      await getAccount(provider.connection, vaultA);
      assert.fail("Vault A should be closed, yaar!");
    } catch (error) {
      assert.ok(error.toString().includes("TokenAccountNotFoundError"));
    }

    try {
      await getAccount(provider.connection, vaultB);
      assert.fail("Vault B should be closed, yaar!");
    } catch (error) {
      assert.ok(error.toString().includes("TokenAccountNotFoundError"));
    }

    try {
      await program.account.escrow.fetch(escrowPda);
      assert.fail("Escrow should be closed, yaar!");
    } catch (error) {
      console.log(error);
      assert.ok(error.toString().includes("Account does not exist"));
    }
  });
});

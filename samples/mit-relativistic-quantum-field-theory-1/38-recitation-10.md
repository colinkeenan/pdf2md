[← Recitation 8](37-recitation-8.md) · [Contents](00-contents.md) · [Problem Set 1 →](39-problem-set-1.md)

---

# Recitation 10

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-10"></a>Recitation 10

**Wentao Cui**

**April 28, 2023**

</div>

## <a id="s-1-the-electroweak-theory-and-the-higgs-mechanism"></a>1 The Electroweak Theory and the Higgs Mechanism

```math
\begin{array}{ll}
\text{1.1 A Toy} & \text{Model} \\ 
\text{We now have} & \text{enough background to discuss one of the most interesting aspects of the Standard Model.} \\ 
\text{In particular,} & \text{we’ll be focusing on the electroweak sector.} \\ 
\end{array}
```

The electroweak sector of the Standard Model is a chiral gauge theory, described by the gauge group SU$`( 2 )_{L} \times`$ U(1)$`L`$. Don’t worry about the word ‘gauge’, the takeaway is that the electroweak Lagrangian is invariant under local SU$`( 2 )_{L} \times`$ U(1) transformations. The subscript $`L`$ here is important, because it means that the SU(2) transformation only acts on left-handed particles. This is why the Standard Model is a chiral theory–it treats left-hand particles diferently from right-handed ones. The U(1) is called hypercharge, which is related to but diferent from U(1)$`\text{ EM }`$.

```math
\begin{array}{ll}
\text{Toy} & \text{Model: Symmetry Structure} \\ 
\text{Let’s} & \text{ make } \text{ this } \text{ concrete } \text{ with } a \text{ toy } \text{ model } \text{ with } 2 \text{ global } \text{ symmetries } U ( 1 )_{L} \times U ( 1 )_{Y} . \text{ Instead } \text{ of } \text{ SU } ( 2 )_{L} \\ 
\text{we’ll} & \text{ consider } U ( 1 )_{L} , \text{ which } \text{ rotates } \text{ left } \text{ and } \text{ right } - \text{ handed } \text{ Weyl } \text{ felds } \text{ as } \\ 
\end{array}
```

```math
\psi_{L} \to e^{i\alpha Q} \psi_{L} , \quad \psi_{R} \to \psi_{R}
```

We also have a hypercharge symmetry, which rotates left and right-handed fermions equally:

```math
\psi_{L} \to e^{i\beta Y} \psi_{L} , \quad \psi_{R} \to e^{i\beta Y} \psi_{R}
```

This one we’ve seen, but the chiral U(1)$`L`$ is new. Note that here $`Q`$ and $`Y`$ are charge operators: let’s assign diferent charges to diferent particles. The particles we will consider are electrons and neutrinos (there is no evidence of right-handed neutrinos, but more on this later)

What does this have to do with the Standard Model? After all, the spinors around us, like electrons and positrons, are Dirac spinors. This is not so in the Standard Model: the fermionic matter is described by Weyl spinors. To see why, consider a Dirac spinor charged under U(1)$`L`$ with $`Q = 1`$, $`\Psi = ( \psi_{L} ,\psi_{R} )^{\dagger}`$. The problem is that the mass term is not invariant under the U(1)$`L`$ symmetry:

```math
\bar{\Psi} \Psi = \psi_{R}^{\dagger} \psi_{L} + \psi_{L}^{\dagger} \psi_{R} \to e^{i\alpha} \psi_{R}^{\dagger} \psi_{L} + e^{- i\alpha} \psi_{L}^{\dagger} \psi_{R}
```

This shouldn’t be surprising, since the mass term couples the left and right Weyl fermions, which transform diferently. Therefore, the Lagrangian has 2 independent Weyl fermions $`\psi_{L,R}`$.

<a id="toy-model-matter-structure"></a>**Toy Model: Matter Structure**<br>
So what are our felds? We need to work with Weyl fermions. Scalars, vectors, and so on can be added, but there is no point in adding Dirac spinors, since massless ones are equivalent to Weyl spinors. Since $`\psi_{L}`$ and $`\psi_{R}`$ are decoupled, they should be thought of as distinct particles, and for instance we can have<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_rec10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p2" href="pdf/mit8_323_s23_rec10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span> more of one-handed particles than we do the other. Inspired by the real world, the fermion felds we’ll work with are a LH electron, RH electron, and LH neutrino:

```math
e_{L} \quad e_{R} \quad \nu_{L}
```

I stress that $`e_{L}`$ and $`e_{R}`$ are decoupled felds: so far, there is no reason to treat them as chiral components of the same feld. Now that we have our felds, we need to specify their charges under each symmetry. We do this in a table:

![Figure 1 (p. 2)](images/mit8_323_s23_rec10-fig-p002-1.png)

_Figure 1 (p. 2)_

The U(1)$`L`$ and U(1)$`Y`$ charges are taken from the Standard Model, and may seem arbitrary to you. However, in our world they are almost uniquely constrained by anomaly cancellation conditions.

We can now write down mass terms. Any mass term in our Lagrangian must be Lorentz-invariant, which constrain us to Majorana and Dirac terms. To add them to the Lagrangian, we must also check they transform trivially under both $`U ( 1 )_{L}`$ and $`U ( 1 )_{Y}`$.

```math
\bullet \text{ Majorana } \text{ masses } : e_{L}^{T} \sigma^{2} e_{L} , \quad e_{R}^{T} \sigma^{2} e_{R} , \quad \nu_{L}^{T} \sigma^{2} \nu_{L} , \quad \nu_{L}^{T} \sigma^{2} e_{L} , \quad e_{L}^{T} \sigma^{2} \nu_{L}
```

These are not invariant under either the U$`( 1 )_{L}`$ or U(1)$`Y`$ symmetries, so are not valid terms in $`\mathcal{L}`$.

- <a id="dirac-masses"></a>Dirac masses: $`e_{L}^{\dagger} e_{R} +`$ h$`.`$c$`. , \quad \nu_{L}^{\dagger} e_{R} +`$ h$`.`$c$`.`$

  These are not invariant under $`U ( 1 )_{Y}`$.

The takeaway from this is that any mass term we can construct is not invariant under our toy electroweak symmetry U$`( 1 )_{L} \times`$ U(1)$`Y`$. But real world electrons and neutrinos have masses, and the 2 components $`e_{L,R}`$ can be thought of as a Dirac fermion with a Dirac mass. We must account for this somehow if our toy theory (and the Standard Model) is to hold any water.

<a id="01-2-the-higgs-mechanism"></a>

## 1.2 The Higgs Mechanism

Enter the Higgs boson. The Higgs is a scalar $`H`$ whose existence allows $`e_{L}`$ and $`e_{R}`$ to couple together. In the electroweak sector, this is done via a Yukawa coupling,

```math
\mathcal{L}_{\text{ EW }} \supset \lambda ( H^{\dagger} e_{R}^{\dagger} e_{L} + h . c . )
```

Since this is a term in our Lagrangian, it must be invariant under U(1)$`L`$ and U(1)$`Y`$. We are therefore able to deduce the U(1) charges of the Higgs.

![Figure 2 (p. 2)](images/mit8_323_s23_rec10-fig-p002-2.png)

_Figure 2 (p. 2)_

The details of the Higgs mechanism are quite intricate, but here I’ll provide a basic description. Through a process called spontaneous symmetry breaking (explain if have time: Mexican hat potential), below the energy of $`v \sim 246`$GeV, the Higgs boson takes on a ‘vacuum expectation value’ (vev), and can be parameterized as:

```math
H ( x ) = \frac{1}{\sqrt{2}} ( v + h ( x ) )
```

<div align="right"><a href="pdf/mit8_323_s23_rec10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_rec10.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

$`v`$ is this constant energy scale, and $`h ( x )`$ is the physical Higgs boson, which is a real scalar feld. It parameterizes fuctuations about its classical value $`v`$. Note that this parameterization is only valid for energies $`E \ll v`$: for larger energies, $`h ( x )`$ is no longer a perturbation and this breaks down. However, 246GeV is an absurdly high energy: the LHC can only probe up to 14TeV. It is of the same order as the Higgs mass $`m_{h} = v/ 2 \sim 125`$GeV, and this is why it took so long to fnd the Higgs.

Let’s take this parameterization, and substitute it into our coupling terms in our Lagrangian:

```math
\mathcal{L}_{\text{ EW }} |_{E \ll v} \supset \frac{\lambda}{\sqrt{2}} [ ( v + h )^{\dagger} e_{R}^{\dagger} e_{L} + e_{L}^{\dagger} e_{R} ( v + h ) ]
```

```math
= \frac{\lambda v}{\sqrt{2}} ( e_{R}^{\dagger} e_{L} + e_{L}^{\dagger} e_{R} ) + \frac{\lambda}{2} ( h^{\dagger} e_{R}^{\dagger} e_{L} + e_{L}^{\dagger} e_{R} h )
```

```math
= \frac{\lambda v}{\sqrt{2}} \bar{e} e + \frac{\lambda}{\sqrt{2}} h \bar{e} e
```

In the second line, we have generated a Dirac mass out of $`e_{L,R}`$. In the last line, we have combined $`e_{L}`$ and $`e_{R}`$ into a Dirac spinor feld, $`e = ( e_{L} ,e_{R} )^{T}`$. We have also generatde 3-point interactions between the electron and the Higgs. (Draw Feynman rules before and after SSB.)

The takeaway from this is that physics splits into 2 regimes:

- $`E \gtrsim v`$ (very high energy): SSB has not occered, and left/right handed $`e_{L} , e_{R}`$ are massless, independent particles which couple to the Higgs via a 3-point interaction.

- $`E \ll v`$ (‘low’ energy): the Higgs has given the electrons a Dirac mass by taking on a vev., in a way that respects chiral gauge symmetry.

The Higgs mechanism in the Standard Model is slightly more complicated, owing to that the chiral symmetry is SU(2)$`L`$ instead of our toy U(1)$`L`$. It also allows for a host of other processes, including the generation of a mass for gauge bosons, and the generation of a photon as a linear combination of the U(1)$`L`$ and $`U ( 1 )_{Y}`$ symmetries.

<a id="neutrino-masses"></a>**Neutrino Masses**<br>
Note that the Higgs cannot generate a neutrino mass not happen for neutrinos, because of the absence of a right-handed $`\nu_{R}`$. This coincides with our world: all neutrinos we have observed are left-handed, and we do not know why. Similarly, the Standard Model does not predict neutrino masses. On the other hand, we know neutrino masses exist via observing neutrino oscillations. This discrepency can be accounted for by adding neutrino masses _to_ the Standard Model. There are two easy ways to do this, but the form of the masses depends on whether neutrinos are Dirac or Majorana, something else we do not know.

- If they are Dirac, then there must be a right-handed neutrino $`\nu_{R}`$ which we have not observed. If it exists we expect it to be very heavy. Neutrino masses can thus be generated by the Higgs, as

  ```math
  \mathcal{L}_{\text{ SM }} \supset \lambda ( H^{\dagger} \nu_{R}^{\dagger} \nu_{L} + h . c . )
  ```

- If they are Majorana, there does not need to be a right-handed $`\nu_{R}`$. We can write the mass term

  ```math
  \mathcal{L}_{\text{ SM }} \supset \lambda ( \nu_{L} \sigma_{2} H ) ( \nu_{L} \sigma_{2} H )
  ```

  From dimensional reasons, we expect the coefcient $`\lambda`$ to by incredibly small, which explains why neutrinos are so light. But even if this is the case, we still need to explain the absence of the right-handed $`\nu_{R}`$.

All in all, neutrinos are one of the least understood aspects of the Standard Model, and a fertile source to look for new physics.


---

[← Recitation 8](37-recitation-8.md) · [Contents](00-contents.md) · [Problem Set 1 →](39-problem-set-1.md)

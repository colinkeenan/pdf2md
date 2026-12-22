[← Problem Set 7](36-problem-set-7.md) · [Contents](00-contents.md) · [Problem Set 9 →](38-problem-set-9.md)

---

# Problem Set 8

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset8.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-8"></a>Prob Set 8

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>Three spins A, B, and C - each with magnitude $`1 / 2`$ - are prepared in a state

<a id="eq-1"></a>

```math
| \psi \rangle = N ( | \uparrow \downarrow \uparrow \rangle + | \downarrow \uparrow \downarrow \rangle + | \uparrow \uparrow \uparrow \rangle ) \qquad \text{(1)}
```

The first spin describes A, the second B, and the third C, all in the $`S_{z}`$ basis.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Determine $`N`$ so that the state is normalized.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the probability that a measurement of $`S_{z}`$ for A gives +$`\frac{\hbar}{2}`$.

Repeat for the same measurement for either B or for C.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Calculate the density matrix of A.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Use (c) to obtain the probabilities of the outcome of $`S_{z}`$ measurements on A. Repeat for $`S_{x}`$ measurements on A.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Sakurai 3.10**

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>Consider two quantum spins in a state

<a id="eq-2"></a>

```math
| \psi \rangle = \frac{1}{\sqrt{2}} ( | 0 , + \rangle + | 1 , 0 \rangle ) \qquad \text{(2)}
```

Here 0$`, 1`$ refer to spin eigenstates in the $`z`$ basis and $`\pm`$ to spin eigenstates in the $`x`$ basis. Find the Schmidt decomposition for this state, and the density matrix for each of the two spins.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>Consider a quantum system $`A`$ in a mixed state described by a density matrix $`\rho_{A}`$. It is possible to regard this mixed state as arising due to entanglement of $`A`$ with some other system $`B`$ such that the composite system $`A + B`$ is in a pure state $`| \psi_{A + B} \rangle`$. The state $`| \psi_{A + B} \rangle`$ is known as a ‘purification’ of $`\rho_{A}`$ in B and satisfies

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Pset8.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset8.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

<a id="eq-3"></a>

```math
Tr_{B} | \psi_{A + B} \rangle \langle \psi_{A + B} | = \rho_{A} \qquad \text{(3)}
```

The purification is clearly not unique. Show that any two purifications of $`\rho_{A}`$ on $`B`$ are related by a unitary operator acting only on subsystem $`B`$. In other words two different purifications $`| \psi_{A + B} \rangle`$ and $`| \psi_{A + B}^{\prime} \rangle`$ satisfy

<a id="eq-4"></a>

```math
| \psi_{A + B}^{\prime} \rangle = U_{B} | \psi_{A + B} \rangle \qquad \text{(4)}
```

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">5. </span>**von Neumann entropy**<br>
The von Neumann entropy of a system described by a density matrix $`\rho`$ is defined as

<a id="eq-5"></a>

```math
S = - Tr\rho \ln \rho \qquad \text{(5)}
```

Prove the following properties of the von Neumann entropy of a quantum system.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>The von Neumann entropy is invariant under unitary transformations of the density matrix $`\rho`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>If $`\rho`$ has $`D`$ non-vanishing eigenvalues then

<a id="eq-6"></a>

```math
S ( \rho ) \leq logD \qquad \text{(6)}
```

with equality only when all the non-zero eigenvalues are equal. This means that the entropy is maximized when the quantum state is chosen randomly.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>If $`\rho_{1}`$ and $`\rho_{2}`$ describe two density matrices for a system, then first show that $`\rho ( \lambda ) = \lambda \rho_{1} + ( 1 - \lambda ) \rho_{2}`$ is also a legitimate density matrix. Next show that

<a id="eq-7"></a>

```math
S ( \rho ( \lambda ) ) \geq \lambda S ( \rho_{1} ) + ( 1 - \lambda ) S ( \rho_{2} ) \qquad \text{(7)}
```

This means that the more ignorant we are about how the state was prepared the higher the von Neumann entropy.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>For a composite system $`A + B`$ in a general mixed state described by density matrix $`\rho_{A + B}`$,

<a id="eq-8"></a>

<!-- pdf2md:fix S ( \rho_{A + B} ) \leq S ( \rho_{A} ) + S_{(} \rho_{B} ) \qquad \text{(8)} -->

```math
S ( \rho_{A + B} ) \leq S ( \rho_{A} ) + S ( \rho_{B} ) \qquad \text{(8)}
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The page prints the last opening bracket as an index, “S₍ρ_B)”, a slip in the problem set’s source; it is written S(ρ_B) here (this improves on the PDF).

with equality for uncorrelated systems where the full density matrix factorizes.

```math
2
```

</div>

</div>


---

[← Problem Set 7](36-problem-set-7.md) · [Contents](00-contents.md) · [Problem Set 9 →](38-problem-set-9.md)

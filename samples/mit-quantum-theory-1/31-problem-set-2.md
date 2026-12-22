[← Problem Set 1](30-problem-set-1.md) · [Contents](00-contents.md) · [Problem Set 3 →](32-problem-set-3.md)

---

# Problem Set 2

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset2.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-2"></a>Prob Set 2

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Sakurai Prob 1.14**

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Adapted from Sakurai Prob 1.17** Two observables $`A_{1}`$ and $`A_{2}`$, which do not involve time explicitly, are known not to commute,

<a id="eq-2"></a>

<!-- pdf2md:fix [ A_{1} ,A_{2} ] = 0 \qquad \text{(2)} -->

```math
[ A_{1} ,A_{2} ] \neq 0 \qquad \text{(2)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The page has ≠ here; its stroke was lost, so that the line read “= 0”.

yet we also know that $`A_{1}`$ and $`A_{2}`$ both commute with a third Hermitian operator $`H`$ (the ‘Hamiltonian’):

<a id="eq-3"></a>

```math
[ A_{1} ,H ] = 0 , \quad [ A_{2} ,H ] = 0 . \qquad \text{(3)}
```

Prove that the eigenstates of $`H`$ are, in general, degenerate.

</div>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">3. </span>(a) Show that the non-Hermitian matrix $`M = \begin{pmatrix} 1 & 1 \\ 0 & 1 \end{pmatrix}`$ has only real eigenvalues, but its eigenvectors do not form a complete set.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Being non-Hermitian, this matrix must violate the real-valuedness condition that we have found for the expectation values of physical observes. Find a vector $`| v \rangle`$ such that $`\langle v | M | v \rangle`$ is complex. (This example illustrates the need to represent real observables by Hermitian operators, and not merely by operators that have real eigenvalues. Since $`\langle v | M | v \rangle`$ can be complex, it clearly cannot be interpreted as an average of the eigenvalues of $`M`$.)

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Pset2.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset2.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">4. </span>Consider the following two matrices

<a id="eq-4"></a>

```math
A = \begin{pmatrix} 1 & 0 & - 1 \\ 0 & 0 & 0 \\ - 1 & 0 & 1 \end{pmatrix} , \quad B = \begin{pmatrix} 2 & 1 & - 1 \\ 1 & 0 & 1 \\ - 1 & 1 & 2 \end{pmatrix} \qquad \text{(4)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that $`A`$ and $`B`$ commute.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the eigenvalues of $`A`$ and $`B`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Find the unitary transformation which simultaneously diagonalizes $`A`$ and $`B`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">5. </span>(a) For a spin-1$`/ 2`$ atom show that the eigenvalues of the spin operator along a general axis $`\hat{n}`$

<a id="eq-5"></a>

```math
S_{\hat{n}} = \vec{S} \cdot \hat{n} \qquad \text{(5)}
```

are $`\pm \tfrac{\hbar}{2}`$. Find the corresponding eigenvectors. You may take the unit vector $`\hat{n}`$ to be

<a id="eq-6"></a>

```math
\hat{n} = ( \sin \theta \cos \phi , \sin \theta \sin \phi , \cos \theta ) \qquad \text{(6)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Represent the two eigenstates as points on the Bloch sphere.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>If the atom is prepared to initially be in the eigenstate of $`S_{\hat{n}}`$ with eigenvalue +$`\frac{\hbar}{2}`$, what is the probablity that a measurement of $`S_{z}`$ will return the value +$`\frac{\hbar}{2}`$? If instead of $`S_{z} , S_{x}`$ is measured what is the probability of obtaining +$`\frac{\hbar}{2}`$?

</div>

</div>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">6. </span>(a) Show that it is impossible for an electron to be in a state such that $`\langle S_{x} \rangle = \langle S_{y} \rangle = \langle S_{z} \rangle = 0`$<br>
(b) Can a spin-1$`/ 2`$ particle be in a state with $`( \langle S_{x} \rangle )^{2} + ( \langle S_{y} \rangle )^{2} +`$

```math
( \langle S_{z} \rangle )^{2} < \left( \tfrac{\hbar}{2} \right)^{2} ?
```

```math
2
```

</div>


---

[← Problem Set 1](30-problem-set-1.md) · [Contents](00-contents.md) · [Problem Set 3 →](32-problem-set-3.md)

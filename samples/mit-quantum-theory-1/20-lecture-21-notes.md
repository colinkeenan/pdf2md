[← Lecture 20 Notes](19-lecture-20-notes.md) · [Contents](00-contents.md) · [Lecture 22 Notes →](21-lecture-22-notes.md)

---

# Lecture 21 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p90" href="pdf/MIT8_321F17_lec21.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 90]</sup></a> <sup>Lecture 21 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-21-nov-22-2017"></a>Lecture 21 (Nov. 22, 2017)

<a id="01-21-1-so-3-versus-su-2"></a>

## 21.1 SO(3) versus SU(2)

As we saw, if we study only the representations of SO(3), we will only find representations with integer spin. However, by considering the Lie algebra $`\mathfrak{so} ( 3 ) \sim = \mathfrak{su}`$(2), we found representations with half-integer spin. These should properly be considered as representations of SU(2), which is a double cover of SO(3), but has the same Lie algebra. Linear representations of SU(2) include both integer and half-integer spins, while linear representations of SO(3) include only integer spins. As representations of SO(3), the half-integer spin representations are what are called _projective_ representations, meaning that they satisfy the group structure only up to a phase:

<a id="eq-21.1"></a>

```math
\mathcal{D} ( R_{1} ) \mathcal{D} ( R_{2} ) = e^{i\xi ( R_{1} ,R_{2} )} \mathcal{D} ( R_{1} R_{2} ) . \qquad \text{(21.1)}
```

The elements of SU(2) are in two-to-one correspondence with the elements of SU(3), which is why we say that SU(2) is a double cover of SO(3). The two SU(2) matrices $`U`$ and $`- U`$ both correspond to the same SO(3) matrix $`R`$. This can be seen directly from the expression

<a id="eq-21.2"></a>

```math
R_{ij} = \frac{1}{2} \operatorname{tr} \left( \sigma_{j} U^{\dagger} \sigma_{i} U \right) , \qquad \text{(21.2)}
```

which expresses a $`3 \times 3`$ rotation matrix $`R`$ in terms of a $`2 \times 2`$ unitary matrix $`U`$. On the homework, you will prove that $`R`$ defined in this way is a proper rotation matrix.

<a id="02-21-2-addition-of-angular-momentum"></a>

## 21.2 Addition of Angular Momentum

Given two systems 1 and 2, with angular momenta $`j_{1}`$ and $`j_{2}`$, respectively, what are the possible total angular momenta for the combined system? We first must choose a basis for the combined Hilbert space $`\mathcal{H}_{1} \otimes \mathcal{H}_{2}`$. We will choose the basis

<a id="eq-21.3"></a>

```math
| j_{1} ,m_{1} ; j_{2} ,m_{2} \rangle = | j_{1} .m_{1} \rangle \otimes | j_{2} ,m_{2} \rangle . \qquad \text{(21.3)}
```

We know how to write down operators on this tensor product Hilbert space. For example, the total angular momentum is

<a id="eq-21.4"></a>

```math
\boldsymbol{J} = \boldsymbol{J}_{1} + \boldsymbol{J}_{2} : = \boldsymbol{J}_{1} \otimes 𝟙_{2} + 𝟙_{1} \otimes \boldsymbol{J}_{2} , \qquad \text{(21.4)}
```

where the rightmost expression makes the meaning completely clear, and the middle expression is a convenient shorthand that suppresses the products with the identity. Note that this combined operator satisfies the angular momentum commutation algebra, $`[ J_{i} ,J_{j} ] = i\epsilon_{ijk} J_{k}`$. (If we took the difference of two angular momenta, rather than the sum, then the result would _not_ satisfy the angular momentum commutation algebra.) Note also that

<a id="eq-21.5"></a>

```math
\left[ J_{1}^{i} ,J_{2}^{j} \right] = 0 , \qquad \text{(21.5)}
```

because the spin operators on one subsystem act trivially on the other subsystem.

We have

<a id="eq-21.6"></a>

```math
\boldsymbol{J}^{2} = \boldsymbol{J}_{1}^{2} + \boldsymbol{J}_{2}^{2} + 2 \boldsymbol{J}_{1} \cdot \boldsymbol{J}_{2} , \qquad \text{(21.6)}
```

from which we see that

<a id="eq-21.7"></a>

```math
\left[ \boldsymbol{J}^{2} , \boldsymbol{J}_{a,z} \right] \neq 0 , \qquad \text{(21.7)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec21.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 90]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p91" href="pdf/MIT8_321F17_lec21.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 91]</sup></a> <sup>Lecture 21 8.321 Quantum Theory I, Fall 2017</sup>

where $`a = 1 , 2`$. Thus, we see that the eigenvalue of $`\boldsymbol{J}^{2}`$ is not a good quantum number in the basis we have chosen, in the sense that the basis we have chosen is not an eigenbasis of $`\boldsymbol{J}^{2}`$.

However, because $`\boldsymbol{J}`$ satisfies the angular momentum commutation algebra, we know that $`\boldsymbol{J}^{2}`$ and $`J_{z}`$ can be simultaneously diagonalized. What are the allowed eigenvalues of $`\left( \boldsymbol{J}^{2} ,J_{z} \right)`$, given $`J_{1}`$ and $`J_{2}`$? As an example, if we consider two spin-$`\frac{1}{2}`$ systems, there are four states in the combined Hilbert space, which can be written in the form

<a id="eq-21.8"></a>

<!-- pdf2md:fix | j_{1} = \frac{1}{2} ,m_{1} ,j_{2} = \frac{1}{2} ,m_{2} \rangle = | + + \rangle , | + - \rangle , |- + \rangle , | - - \rangle . \qquad \text{(21.8)} -->

```math
| j_{1} = \frac{1}{2} ,m_{1} ,j_{2} = \frac{1}{2} ,m_{2} \rangle = | + + \rangle , | + - \rangle , |- + \rangle , | - - \rangle . \qquad \text{(21.8)}
```

Clearly,

<a id="eq-21.9"></a>

```math
J_{z} | + + \rangle = | + + \rangle , \qquad \text{(21.9)}
```

which implies that $`m`$ = +1 for $`| + + \rangle`$. Similarly, we find $`m = - 1`$ for $`| - - \rangle`$, and $`m = 0`$ for both $`| + - \rangle`$ and $`|- + \rangle`$. These organize into a singlet $`j = 0`$,

<a id="eq-21.10"></a>

```math
\frac{1}{\sqrt{2}} ( | + - \rangle - | - + \rangle ) , \qquad \text{(21.10)}
```

and a triplet $`j = 1`$,

<a id="eq-21.11"></a>

```math
\begin{aligned} & \quad | + + \rangle , \\ & \quad \frac{1}{\sqrt{2}} ( | + - \rangle + |- + \rangle ) , \\ & \quad | - - \rangle . \end{aligned} \qquad \text{(21.11)}
```

In general, we want to know what the coefficients are for the change of basis from $`| j_{1} ,m_{1} ; j_{2} ,m_{2} \rangle`$ to the new basis $`| j,m ; j_{1} ,j_{2} \rangle`$, i.e., the coefficients

<a id="eq-21.12"></a>

```math
\langle j_{1} ,m_{1} ; j_{2} ,m_{2} | j,m ; j_{1} ,j_{2} \rangle . \qquad \text{(21.12)}
```

These are known as _Clebsch–Gordon coefficients_. We now discuss some general properties of Clebsch–Gordon coefficients:

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>The Clebsch–Gordon coefficients are zero unless $`m = m_{1} + m_{2}`$. To see this, note that

<a id="eq-21.13"></a>

```math
J_{z} - J_{1 ,z} - J_{2 ,z} = 0 \qquad \text{(21.13)}
```

as an operator. In particular,

<a id="eq-21.14"></a>

```math
( J_{z} - J_{1 ,z} - J_{2 ,z} ) | j,m ; j_{1} ,j_{2} \rangle = 0 . \qquad \text{(21.14)}
```

Then,

<a id="eq-21.15"></a>

```math
\langle j_{1} ,m_{1} ; j_{2} ,m_{2} | ( J_{z} - J_{1 ,z} - J_{2 ,z} ) | j,m ; j_{1} ,j_{2} \rangle = 0 . \qquad \text{(21.15)}
```

Acting with $`J_{z}`$ to the right and with $`J_{i,z}`$ to the left, this gives us

<a id="eq-21.16"></a>

```math
( m - m_{1} - m_{2} ) \langle j_{1} ,m_{1} ; j_{2} ,m_{2} | j,m ; j_{1} ,j_{2} \rangle = 0 . \qquad \text{(21.16)}
```

Thus, the Clebsch–Gordon coefficient must vanish unless $`m = m_{1} + m_{2}`$.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>The Clebsch–Gordon coefficients vanish unless $`| j_{1} - j_{2} |\leq j \leq j_{1} + j_{2}`$. As a consistency check, we can see that this condition gives the correct number of states. In the basis $`| j_{1} ,m_{1} ; j_{2} .m_{2} \rangle`$, we can see that the total number of states is

<a id="eq-21.17"></a>

```math
( 2 j_{1} + 1 ) ( 2 j_{2} + 1 ) , \qquad \text{(21.17)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec21.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 91]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p92" href="pdf/MIT8_321F17_lec21.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 92]</sup></a> <sup>Lecture 21 8.321 Quantum Theory I, Fall 2017</sup>

because subsystem $`i`$ has 2$`j_{i} + 1`$ possible states. We can similarly count the number of states in the basis $`| j,m ; j_{1} ,j_{2} \rangle`$, assuming that $`| j_{1} - j_{2} |\leq j \leq j_{1} + j_{2}`$. For each $`j`$, there are 2$`j + 1`$ states, and $`j`$ runs between $`| j_{1} - j_{2} |`$ and $`j_{1} + j_{2}`$. We further assume that every $`j`$ in this range occurs, but with two successive $`j`$ values differing by 1 and not by $`\frac{1}{2}`$. This gives the total number of states as

<a id="eq-21.18"></a>

```math
\sum_{j = j_{1} - j_{2}}^{j_{1} + j_{2}} ( 2 j + 1 ) = ( 2 j_{1} + 1 ) ( 2 j_{2} + 1 ) , \qquad \text{(21.18)}
```

where we have assumed $`j_{1} \geq j_{2}`$, without loss of generality.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>If $`j_{1}`$ and $`j_{2}`$ are both half-integer (by which we mean an integer plus $`\tfrac{1}{2}`$) or both integer, then $`j`$ is integer. To see this, note that under a 2$`\pi`$ rotation, both subsystems will acquire the same phase ($`- 1`$ if they are both half-integer, or +1 if they are both integer), and so the total system acquires no phase. Thus, the combined system has integer angular momentum. Using the same type of argument, we see that the converse is also true: if only one of $`( j_{1} ,j_{2} )`$ is half-integer, then $`j`$ is half-integer.

</div>

<a id="03-21-3-discrete-symmetries"></a>

## 21.3 Discrete Symmetries

We now move on to discuss parity (a.k.a. inversion). Let $`\Pi`$ be the operator that implements the parity transformation. By this, we mean that

<a id="eq-21.19"></a>

```math
| \alpha \rangle \to \Pi | \alpha \rangle : = | \alpha_{\Pi} \rangle \qquad \text{(21.19)}
```

under the parity transformation $`\boldsymbol{x} \to - \boldsymbol{x}`$. We require that

<a id="eq-21.20"></a>

```math
\langle \alpha_{\Pi} | \boldsymbol{x} | \alpha_{\Pi} \rangle = - \langle \alpha | \boldsymbol{x} | \beta \rangle , \qquad \text{(21.20)}
```

which implies that

<a id="eq-21.21"></a>

```math
\Pi^{\dagger} \boldsymbol{x} \Pi = - \boldsymbol{x} . \qquad \text{(21.21)}
```

In other words,

<a id="eq-21.22"></a>

```math
\{ \boldsymbol{x} , \Pi \} = 0 , \qquad \text{(21.22)}
```

where $`\{\cdot , \cdot \}`$ is the anticommutator.

Two successive inversions do nothing, i.e., $`\Pi`$<sup>2</sup> $`= 𝟙`$. This implies that the eigenvalues of $`\Pi`$ are $`\pm 1`$. States with eigenvalue +1 are called _even_ under parity, and states with eigenvalue $`- 1`$ are called _odd_. Operators that are odd under parity must anticommute with $`\Pi`$. For example, $`\boldsymbol{p}`$ is odd, as $`\boldsymbol{p} \to - \boldsymbol{p}`$ under parity, so

<a id="eq-21.23"></a>

```math
\{ \boldsymbol{p} , \Pi \} = 0 . \qquad \text{(21.23)}
```

What about angular momentum? For a general rotation (not necessarily a proper rotation),

<a id="eq-21.24"></a>

```math
\Pi R ( \theta , \hat{\boldsymbol{n}} ) = R ( \theta , \hat{\boldsymbol{n}} ) \Pi . \qquad \text{(21.24)}
```

That is, parity and rotation commute with one another. This implies that $`[ \Pi , \boldsymbol{J} ] = 0`$. In general, $`\boldsymbol{J} = \boldsymbol{L} + \boldsymbol{S}`$. We can see that $`\boldsymbol{L} = \boldsymbol{x} \times \boldsymbol{p}`$ is even under parity, because $`\boldsymbol{x}`$ and $`\boldsymbol{p}`$ are each odd. Because $`\boldsymbol{J}`$ and $`\boldsymbol{L}`$ are both even under parity, we conclude that $`\boldsymbol{S}`$ must also be even under parity.


---

[← Lecture 20 Notes](19-lecture-20-notes.md) · [Contents](00-contents.md) · [Lecture 22 Notes →](21-lecture-22-notes.md)
